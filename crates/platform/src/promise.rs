//! Awaiting a JavaScript promise. `wasm-bindgen-futures` does this too, but
//! `platform` takes only `web-sys`, `js-sys` and `wasm-bindgen` (ADR-0035 §2),
//! and a call needs no more than this.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use js_sys::Promise;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

type Settled = Result<JsValue, JsValue>;
type Callback = Closure<dyn FnMut(JsValue)>;

#[derive(Default)]
struct State {
    settled: Option<Settled>,
    waker: Option<Waker>,
}

/// What `promise` settles with: its value, or what it was rejected with.
pub(crate) fn settle(promise: &Promise) -> impl Future<Output = Settled> {
    let state = Rc::new(RefCell::new(State::default()));
    let on = |ok: bool| {
        let state = Rc::clone(&state);
        Closure::once(move |value: JsValue| {
            let mut state = state.borrow_mut();
            state.settled = Some(if ok { Ok(value) } else { Err(value) });
            if let Some(waker) = state.waker.take() {
                waker.wake();
            }
        })
    };
    let (resolve, reject) = (on(true), on(false));
    // The returned promise settles with the callbacks' results, which say nothing.
    drop(promise.then2(&resolve, &reject));
    Settling {
        state,
        callbacks: Some((resolve, reject)),
    }
}

/// Holds both callbacks: the promise calls one of them when it settles, and
/// calling one that was dropped would throw.
struct Settling {
    state: Rc<RefCell<State>>,
    callbacks: Option<(Callback, Callback)>,
}

impl Drop for Settling {
    /// Dropped before the promise settles, as when the task awaiting it is
    /// cancelled: the callbacks are left to the promise, which still calls one.
    fn drop(&mut self) {
        if self.state.borrow().settled.is_none()
            && let Some((resolve, reject)) = self.callbacks.take()
        {
            resolve.forget();
            reject.forget();
        }
    }
}

impl Future for Settling {
    type Output = Settled;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Settled> {
        let mut state = self.state.borrow_mut();
        if let Some(settled) = state.settled.take() {
            return Poll::Ready(settled);
        }
        state.waker = Some(context.waker().clone());
        Poll::Pending
    }
}
