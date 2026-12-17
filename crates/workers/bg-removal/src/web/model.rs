//! The model: parsed once per worker, and its bytes kept in Cache Storage under
//! its content-hashed URL (ADR-0033, amendment on the self-hosted model). No
//! other source is tried, and the bytes are not hashed again.

use std::cell::RefCell;

use js_sys::{Array, Date, Function, Promise, Reflect, Uint8Array};
use logic_bg_removal::{Model, Size};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsError, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AbortController, Cache, CacheStorage, ReadableStreamDefaultReader, Request, RequestInit,
    Response, WorkerGlobalScope,
};

use super::message;
use crate::deadline::{self, Cause, Wait};

/// This worker's cache, which holds one model.
const CACHE: &str = "bg-removal-model";
/// What transformers.js left behind on `main`: the same model, about 26 MB.
const REACT_CACHE: &str = "transformers-cache";

thread_local! {
    /// The parsed model and the URL it came from. A worker is one thread, and
    /// the entry runs one request at a time.
    static MODEL: RefCell<Option<(String, Model)>> = const { RefCell::new(None) };
}

/// Runs the loaded model.
pub(super) fn run(tensor: &[f32], size: Size) -> Result<Vec<f32>, JsError> {
    MODEL.with_borrow_mut(|model| {
        let (_, model) = model
            .as_mut()
            .ok_or_else(|| JsError::new("The model is not loaded"))?;
        model
            .run(tensor, size)
            .map_err(|e| JsError::new(&e.to_string()))
    })
}

/// Loads the model at `url`, unless it is loaded. `progress` gets the percentage
/// of a download; a model from the cache reports nothing.
pub(super) async fn load(url: &str, progress: impl Fn(f64)) -> Result<(), JsError> {
    if MODEL.with_borrow(|model| matches!(model, Some((of, _)) if of == url)) {
        return Ok(());
    }
    let storage = storage();
    let cache = match &storage {
        Some(storage) => open(storage).await,
        None => None,
    };
    if let Some(cache) = &cache
        && let Some(bytes) = cached(cache, url).await
    {
        return match Model::parse(&bytes) {
            Ok(model) => {
                keep(url, model);
                Ok(())
            }
            // A copy that does not parse would fail every later run, so it goes.
            Err(error) => {
                forget(cache, url).await;
                Err(JsError::new(&error.to_string()))
            }
        };
    }
    let mut bytes = download(url, progress).await?;
    let model = Model::parse(&bytes).map_err(|e| JsError::new(&e.to_string()))?;
    keep(url, model);
    // Stored only once it parsed: a server's error page under a 200 is not kept.
    if let (Some(storage), Some(cache)) = (&storage, &cache)
        && store(cache, url, &mut bytes).await
    {
        prune(cache, url).await;
        settle(Ok(storage.delete(REACT_CACHE))).await;
    }
    Ok(())
}

fn keep(url: &str, model: Model) {
    MODEL.set(Some((url.to_owned(), model)));
}

fn scope() -> WorkerGlobalScope {
    js_sys::global().unchecked_into()
}

/// Cache Storage, which an insecure context and some private windows lack. The
/// model is then downloaded for each worker, as the HTTP cache allows.
fn storage() -> Option<CacheStorage> {
    scope()
        .caches()
        .ok()
        .filter(|caches| !caches.is_undefined())
}

/// A cache's promise, whose failure only costs the next download.
async fn settle(promise: Result<Promise, JsValue>) -> Option<JsValue> {
    JsFuture::from(promise.ok()?).await.ok()
}

async fn open(storage: &CacheStorage) -> Option<Cache> {
    settle(Ok(storage.open(CACHE)))
        .await
        .map(JsCast::unchecked_into)
}

async fn cached(cache: &Cache, url: &str) -> Option<Vec<u8>> {
    let hit = settle(Ok(cache.match_with_str(url))).await?;
    let response: Response = hit.dyn_into().ok()?;
    let buffer = settle(response.array_buffer()).await?;
    Some(Uint8Array::new(&buffer).to_vec())
}

async fn forget(cache: &Cache, url: &str) {
    settle(Ok(cache.delete_with_str(url))).await;
}

/// Whether the cache took the copy.
async fn store(cache: &Cache, url: &str, bytes: &mut [u8]) -> bool {
    let Ok(response) = Response::new_with_opt_u8_array(Some(bytes)) else {
        return false;
    };
    settle(Ok(cache.put_with_str(url, &response)))
        .await
        .is_some()
}

/// Deletes every entry but `url`'s: a model under an older hash.
async fn prune(cache: &Cache, url: &str) {
    let Ok(kept) = Request::new_with_str(url) else {
        return;
    };
    let Some(keys) = settle(Ok(cache.keys())).await else {
        return;
    };
    for key in Array::from(&keys).iter() {
        let request: Request = key.unchecked_into();
        if request.url() != kept.url() {
            settle(Ok(cache.delete_with_request(&request))).await;
        }
    }
}

/// What the deadline's timer rejects with.
const TIMED_OUT: &str = "timed out";

fn failed(why: &str) -> JsError {
    JsError::new(&format!("Failed to load the model: {why}"))
}

/// A promise that rejects with [`TIMED_OUT`] after `ms` milliseconds, the timer's
/// handle to clear, and the callback it runs. The caller keeps the callback until
/// the timer has fired or been cleared, and then drops it, which frees what it
/// holds.
fn timer(ms: u32) -> (Promise, i32, Closure<dyn FnMut()>) {
    let mut timer = None;
    let promise = Promise::new(&mut |_, reject: Function| {
        let fire = Closure::once(move || {
            drop(reject.call1(&JsValue::NULL, &JsValue::from_str(TIMED_OUT)));
        });
        let handle = scope()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                fire.as_ref().unchecked_ref(),
                i32::try_from(ms).unwrap_or(i32::MAX),
            )
            .unwrap_or(0);
        timer = Some((handle, fire));
    });
    // A promise runs its executor before `new` returns, so there is always a timer.
    let (handle, fire) = timer.unwrap_or_else(|| (0, Closure::once(|| {})));
    (promise, handle, fire)
}

/// The page's monotonic clock in milliseconds, which a change of the system clock
/// does not move.
fn now() -> f64 {
    scope()
        .performance()
        .map_or_else(Date::now, |clock| clock.now())
}

/// The milliseconds since `started`, as the deadline counts them.
fn elapsed(started: f64) -> u32 {
    let ms = (now() - started).clamp(0.0, f64::from(u32::MAX));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to the range of a u32 above"
    )]
    let ms = ms as u32;
    ms
}

/// Waits for `promise` of the download that began at `started`, within what
/// [`deadline::next`] allows. When that runs out the request is aborted, which
/// ends the stream too, and the refusal says which bound it was.
async fn within(
    abort: &AbortController,
    promise: Promise,
    started: f64,
) -> Result<JsValue, JsError> {
    let (ms, cause) = match deadline::next(elapsed(started)) {
        Wait::For(ms, cause) => (ms, cause),
        Wait::Over => {
            abort.abort();
            // The request just ended rejects `promise`: something has to take it.
            wasm_bindgen_futures::spawn_local(async move {
                drop(JsFuture::from(promise).await);
            });
            return Err(failed(&deadline::reason(Cause::TooSlow)));
        }
    };
    let (late, handle, fire) = timer(ms);
    let raced = JsFuture::from(Promise::race(&Array::of2(&promise, &late))).await;
    scope().clear_timeout_with_handle(handle);
    drop(fire);
    raced.map_err(|error| {
        if error.as_string().as_deref() == Some(TIMED_OUT) {
            abort.abort();
            failed(&deadline::reason(cause))
        } else {
            failed(&message(&error))
        }
    })
}

async fn download(url: &str, progress: impl Fn(f64)) -> Result<Vec<u8>, JsError> {
    let network = |e: JsValue| failed(&message(&e));
    let abort = AbortController::new().map_err(network)?;
    let init = RequestInit::new();
    init.set_signal(Some(&abort.signal()));
    let started = now();
    let response: Response = within(&abort, scope().fetch_with_str_and_init(url, &init), started)
        .await?
        .unchecked_into();
    if !response.ok() {
        return Err(failed(&format!("HTTP {}", response.status())));
    }
    let total = response
        .headers()
        .get("content-length")
        .ok()
        .flatten()
        .and_then(|length| length.parse::<u32>().ok())
        .filter(|&total| total > 0);
    let reader: ReadableStreamDefaultReader = response
        .body()
        .ok_or_else(|| failed("the response has no body"))?
        .get_reader()
        .unchecked_into();
    let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut reported = None;
    loop {
        let chunk = within(&abort, reader.read(), started).await?;
        let field = |name: &str| Reflect::get(&chunk, &JsValue::from_str(name)).map_err(network);
        if field("done")?.is_truthy() {
            return Ok(bytes);
        }
        let value: Uint8Array = field("value")?.unchecked_into();
        let start = bytes.len();
        bytes.resize(start + value.length() as usize, 0);
        if let Some(room) = bytes.get_mut(start..) {
            value.copy_to(room);
        }
        if let Some(total) = total {
            // A compressed response is longer than its `content-length`.
            let percent = (bytes.len() as u64 * 100 / u64::from(total)).min(100);
            if reported != Some(percent) {
                reported = Some(percent);
                progress(f64::from(u32::try_from(percent).unwrap_or(100)));
            }
        }
    }
}
