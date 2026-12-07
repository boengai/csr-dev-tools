//! The model: parsed once per worker, and its bytes kept in Cache Storage under
//! its content-hashed URL (ADR-0033, amendment on the self-hosted model). No
//! other source is tried, and the bytes are not hashed again.

use std::cell::RefCell;

use js_sys::{Array, Promise, Reflect, Uint8Array};
use logic_bg_removal::{Model, Size};
use wasm_bindgen::{JsCast, JsError, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Cache, CacheStorage, ReadableStreamDefaultReader, Request, Response, WorkerGlobalScope,
};

use super::message;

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

async fn download(url: &str, progress: impl Fn(f64)) -> Result<Vec<u8>, JsError> {
    let failed = |why: &str| JsError::new(&format!("Failed to load the model: {why}"));
    let network = |e: JsValue| failed(&message(&e));
    let response: Response = JsFuture::from(scope().fetch_with_str(url))
        .await
        .map_err(network)?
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
        let chunk = JsFuture::from(reader.read()).await.map_err(network)?;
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
