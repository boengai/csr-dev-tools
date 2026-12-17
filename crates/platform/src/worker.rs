//! The worker bridge: one typed, message-correlated bridge to a module worker
//! (ADR-0033 §4, ADR-0040), for every worker whatever it is written in. It
//! ports the invariants of `main`'s `createWorkerBridge`:
//!
//! - one id per call, one listener per worker, so calls in flight cannot swap
//!   replies;
//! - `{id, result}`, `{id, error}` and a non-terminal `{id, progress}`;
//! - a worker that fails (its script does not load, it throws, it sends what
//!   cannot be deserialized) ends every call in flight and is dropped, and no
//!   call can wait on a dead worker;
//! - any abort, [`WorkerBridge::cancel`] or a call's `timeout`, terminates the
//!   worker, the only way to stop a runaway job, and ends every call in flight
//!   with [`WorkerError::Cancelled`] or [`WorkerError::TimedOut`];
//! - the worker is created lazily, on the first call and again after it was
//!   dropped.
//!
//! ```ignore
//! let regex = WorkerBridge::shared(WorkerPackage::Regex);
//! let reply = regex
//!     .call(Payload::text(request), CallOptions::new().timeout(Duration::from_millis(2000)))
//!     .await;
//! ```
//!
//! # The worker's side
//!
//! The bridge spawns `entry.js` of the package's folder (ADR-0040 §3), which
//! the build writes from one template, and which speaks this protocol. The
//! request is `{ id, payload }` and the payload is a string or a `Uint8Array`,
//! whichever the caller sent. Each reply is one of
//!
//! - `{ id, result }`, with a string or a `Uint8Array`: the call's end;
//! - `{ id, error }`, with a string: the call's end, as [`WorkerError::Handler`];
//! - `{ id, progress }`, with a number: not an end, handed to the call's
//!   `on_progress`.
//!
//! An `id` that no call in flight has is ignored, and so is a message with no
//! numeric `id`. A `Uint8Array` result's buffer is transferred, not copied; the
//! request's bytes were copied into a fresh buffer that the bridge transfers.
//! The entry sets `onmessage` synchronously, so no request is lost while the
//! package loads, and hands each payload to the package's one exported function,
//! `handle(payload, progress)`, which returns a string or bytes, or throws. A
//! `WebAssembly.RuntimeError` (a panic) is not an `{ id, error }`: the entry lets
//! it escape, so the worker's `error` event fires and the bridge drops a worker
//! whose memory a trap left half-written.

use crate::workers::WorkerPackage;

pub use messages::{CallOptions, Payload, WorkerError};

mod messages;
#[cfg(any(target_arch = "wasm32", test))]
mod state;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(all(test, target_arch = "wasm32"))]
mod browser_tests;

/// A handle on the bridge to one worker package. Clones share the worker, and
/// the worker is terminated when the last of them is dropped.
#[derive(Clone)]
pub struct WorkerBridge {
    #[cfg(target_arch = "wasm32")]
    core: state::Core<web::WebHost>,
}

impl WorkerBridge {
    /// The bridge to `package`'s worker, which is not spawned until a call.
    pub fn new(package: WorkerPackage) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self::from_entry_url(package.entry_url())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = package;
            Self {}
        }
    }

    /// The one bridge to `package` that the page shares, made on first use. A
    /// Tool takes this one, so that two components calling the same worker use
    /// one worker and one pending table.
    pub fn shared(package: WorkerPackage) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            shared::of(package, Self::new)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::new(package)
        }
    }

    /// Sends `payload` to the worker, spawning it if there is none, and returns
    /// the call. The request is sent now, not when the call is first polled. A
    /// call dropped before it ends is forgotten, and its late reply ignored;
    /// the worker keeps running. To stop a runaway job use [`Self::cancel`] or
    /// a `timeout`.
    pub fn call(&self, payload: Payload, options: CallOptions) -> Call {
        #[cfg(target_arch = "wasm32")]
        {
            Call(self.core.call(payload, options))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (payload, options);
            Call(Some(Err(WorkerError::Unsupported)))
        }
    }

    /// Terminates the worker and ends every call in flight with
    /// [`WorkerError::Cancelled`]. The next call spawns a new worker. With no
    /// worker there is nothing to do.
    pub fn cancel(&self) {
        #[cfg(target_arch = "wasm32")]
        self.core.cancel();
    }

    /// Whether a call is in flight.
    pub fn has_pending(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.core.has_pending()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            false
        }
    }

    /// A bridge to the worker whose entry module is at `url`. Browser tests start
    /// a stand-in worker through it: no package ships yet.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn from_entry_url(url: String) -> Self {
        Self {
            core: state::Core::new(web::WebHost::new(url)),
        }
    }
}

/// A call's reply: the worker's result, or why there is none.
#[cfg(target_arch = "wasm32")]
#[must_use = "a call's reply is lost if it is dropped: the request was sent, but nothing reads the result"]
pub struct Call(state::Call<web::WebHost>);

#[cfg(target_arch = "wasm32")]
impl std::future::Future for Call {
    type Output = Result<Payload, WorkerError>;

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        std::pin::Pin::new(&mut self.0).poll(context)
    }
}

/// A call's reply: the worker's result, or why there is none.
#[cfg(not(target_arch = "wasm32"))]
#[must_use = "a call's reply is lost if it is dropped: the request was sent, but nothing reads the result"]
pub struct Call(Option<Result<Payload, WorkerError>>);

#[cfg(not(target_arch = "wasm32"))]
impl std::future::Future for Call {
    type Output = Result<Payload, WorkerError>;

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        std::task::Poll::Ready(self.0.take().unwrap_or(Err(WorkerError::Unsupported)))
    }
}

/// The page's one bridge per key, kept where a Tool's component can reach it.
#[cfg(any(target_arch = "wasm32", test))]
mod shared {
    use std::collections::HashMap;
    use std::hash::Hash;

    /// The value kept under `key`, made by `make` the first time.
    pub(super) fn shared_in<K: Hash + Eq + Copy, V: Clone>(
        kept: &mut HashMap<K, V>,
        key: K,
        make: impl FnOnce(K) -> V,
    ) -> V {
        kept.entry(key).or_insert_with(|| make(key)).clone()
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn of(
        package: crate::workers::WorkerPackage,
        make: impl FnOnce(crate::workers::WorkerPackage) -> super::WorkerBridge,
    ) -> super::WorkerBridge {
        use std::cell::RefCell;

        thread_local! {
            static BRIDGES: RefCell<HashMap<crate::workers::WorkerPackage, super::WorkerBridge>> =
                RefCell::new(HashMap::new());
        }
        BRIDGES.with(|bridges| shared_in(&mut bridges.borrow_mut(), package, make))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_call_on_the_host_is_unsupported() {
        use std::future::Future;
        use std::pin::pin;
        use std::task::{Context, Poll, Waker};

        let poll = |call: Call| pin!(call).poll(&mut Context::from_waker(Waker::noop()));
        assert_eq!(
            poll(Call(Some(Err(WorkerError::Unsupported)))),
            Poll::Ready(Err(WorkerError::Unsupported))
        );
        assert_eq!(poll(Call(None)), Poll::Ready(Err(WorkerError::Unsupported)));
    }

    #[test]
    fn the_page_keeps_one_value_per_key_and_makes_it_once() {
        let mut kept = HashMap::new();
        let mut made = 0;
        for _ in 0..3 {
            let value = shared::shared_in(&mut kept, 7_u8, |key| {
                made += 1;
                format!("bridge {key}")
            });
            assert_eq!(value, "bridge 7");
        }
        assert_eq!(
            shared::shared_in(&mut kept, 8_u8, |key| format!("bridge {key}")),
            "bridge 8"
        );
        assert_eq!(made, 1);
    }
}
