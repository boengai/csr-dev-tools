//! Awaiting a JavaScript promise. `wasm-bindgen-futures` does this too, but
//! `platform` takes only `web-sys`, `js-sys` and `wasm-bindgen` (ADR-0035 §2),
//! and a call needs no more than this.
//!
//! [`Settling`] is generic over what settles and over the callbacks it holds,
//! so its keep-or-leak rule runs in native tests; [`settle`] fills it with a
//! promise's two closures.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// Callbacks a promise may still call. Leaking them leaves them to the
/// promise; dropping them would make a later call throw.
pub(crate) trait Leak {
    fn leak(self);
}

struct State<T> {
    settled: Option<T>,
    waker: Option<Waker>,
}

/// Where a callback puts what the promise settled with, waking the future.
pub(crate) struct Slot<T>(Rc<RefCell<State<T>>>);

impl<T> Clone for Slot<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T> Slot<T> {
    pub(crate) fn fill(&self, settled: T) {
        // The borrow ends before the wake: a waker that polls the future
        // from here borrows the same state again.
        let waker = {
            let mut state = self.0.borrow_mut();
            state.settled = Some(settled);
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// The future: ready with what the promise settled with. It holds the
/// callbacks until then, and drops them once it has handed the result on.
pub(crate) struct Settling<T, C: Leak> {
    state: Rc<RefCell<State<T>>>,
    callbacks: Option<C>,
}

impl<T, C: Leak> Settling<T, C> {
    /// A future with no result yet, and the slot its callbacks fill.
    /// `callbacks` builds them, each with its own clone of the slot.
    pub(crate) fn new(callbacks: impl FnOnce(&Slot<T>) -> C) -> Self {
        let state = Rc::new(RefCell::new(State {
            settled: None,
            waker: None,
        }));
        let callbacks = callbacks(&Slot(Rc::clone(&state)));
        Self {
            state,
            callbacks: Some(callbacks),
        }
    }
}

// Nothing in it is pinned: `poll` only reaches through the `Rc`.
impl<T, C: Leak> Unpin for Settling<T, C> {}

impl<T, C: Leak> Drop for Settling<T, C> {
    /// Dropped before the promise settles, as when the task awaiting it is
    /// cancelled: the callbacks are left to the promise, which still calls
    /// one. Once it has settled they are dropped here, or already were.
    fn drop(&mut self) {
        if self.state.borrow().settled.is_none()
            && let Some(callbacks) = self.callbacks.take()
        {
            callbacks.leak();
        }
    }
}

impl<T, C: Leak> Future for Settling<T, C> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<T> {
        let this = Pin::into_inner(self);
        let settled = this.state.borrow_mut().settled.take();
        if let Some(settled) = settled {
            // The promise has called one callback and never calls the other.
            this.callbacks = None;
            return Poll::Ready(settled);
        }
        this.state.borrow_mut().waker = Some(context.waker().clone());
        Poll::Pending
    }
}

#[cfg(target_arch = "wasm32")]
mod js {
    use js_sys::Promise;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;

    use super::{Leak, Settling};

    type Settled = Result<JsValue, JsValue>;
    type Callback = Closure<dyn FnMut(JsValue)>;

    impl Leak for (Callback, Callback) {
        fn leak(self) {
            self.0.forget();
            self.1.forget();
        }
    }

    /// What `promise` settles with: its value, or what it was rejected with.
    /// The callbacks are attached now, so a rejection is handled even if the
    /// future is never polled.
    pub(crate) fn settle(promise: &Promise) -> Settling<Settled, (Callback, Callback)> {
        Settling::new(|slot| {
            let on = |ok: bool| {
                let slot = slot.clone();
                Closure::once(move |value: JsValue| {
                    slot.fill(if ok { Ok(value) } else { Err(value) });
                })
            };
            let (resolve, reject) = (on(true), on(false));
            // The returned promise settles with the callbacks' results, which say nothing.
            drop(promise.then2(&resolve, &reject));
            (resolve, reject)
        })
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use js::settle;

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::pin::pin;

    use super::*;

    /// Counts how its callbacks ended: leaked to the promise, or dropped.
    #[derive(Default)]
    struct Ends {
        leaked: Cell<u32>,
        dropped: Cell<u32>,
    }

    struct Fake(Rc<Ends>, Option<Slot<u8>>);

    impl Leak for Fake {
        fn leak(mut self) {
            self.0.leaked.set(self.0.leaked.get() + 1);
            // A leaked callback is never dropped.
            self.1 = None;
            std::mem::forget(self);
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            self.0.dropped.set(self.0.dropped.get() + 1);
        }
    }

    /// A future, its slot, and what happened to its callbacks.
    fn settling() -> (Settling<u8, Fake>, Slot<u8>, Rc<Ends>) {
        let ends = Rc::new(Ends::default());
        let mut kept = None;
        let future = Settling::new(|slot| {
            kept = Some(slot.clone());
            Fake(Rc::clone(&ends), Some(slot.clone()))
        });
        (future, kept.unwrap(), ends)
    }

    fn poll(future: Pin<&mut Settling<u8, Fake>>) -> Poll<u8> {
        future.poll(&mut Context::from_waker(Waker::noop()))
    }

    #[test]
    fn pending_until_the_slot_is_filled_then_ready_with_it() {
        let (future, slot, _) = settling();
        let mut future = pin!(future);
        assert_eq!(poll(future.as_mut()), Poll::Pending);
        slot.fill(7);
        assert_eq!(poll(future.as_mut()), Poll::Ready(7));
    }

    #[test]
    fn fill_releases_the_slot_before_waking() {
        use std::cell::Cell;
        use std::sync::Arc;
        use std::task::Wake;

        thread_local! {
            static WOKEN_SLOT: RefCell<Option<Slot<u8>>> = const { RefCell::new(None) };
            static SLOT_IS_FREE: Cell<Option<bool>> = const { Cell::new(None) };
        }

        /// Woken by `fill`, it borrows the state the way a poll does.
        struct Probe;

        impl Wake for Probe {
            fn wake(self: Arc<Self>) {
                let free = WOKEN_SLOT.with(|slot| {
                    slot.borrow()
                        .as_ref()
                        .is_some_and(|slot| slot.0.try_borrow_mut().is_ok())
                });
                SLOT_IS_FREE.with(|seen| seen.set(Some(free)));
            }
        }

        let (future, slot, _) = settling();
        let mut future = pin!(future);
        let waker = Waker::from(Arc::new(Probe));
        assert_eq!(
            future.as_mut().poll(&mut Context::from_waker(&waker)),
            Poll::Pending
        );
        WOKEN_SLOT.with(|held| *held.borrow_mut() = Some(slot.clone()));

        slot.fill(7);

        assert_eq!(SLOT_IS_FREE.with(Cell::get), Some(true));
        assert_eq!(poll(future.as_mut()), Poll::Ready(7));
    }

    #[test]
    fn dropped_while_pending_leaks_the_callbacks_to_the_promise() {
        let (future, _slot, ends) = settling();
        drop(future);
        assert_eq!((ends.leaked.get(), ends.dropped.get()), (1, 0));
    }

    #[test]
    fn dropped_after_handing_on_the_result_drops_the_callbacks() {
        let (future, slot, ends) = settling();
        let mut future = Box::pin(future);
        slot.fill(7);
        assert_eq!(poll(future.as_mut()), Poll::Ready(7));
        drop(future);
        assert_eq!((ends.leaked.get(), ends.dropped.get()), (0, 1));
    }

    #[test]
    fn dropped_settled_but_unpolled_drops_the_callbacks() {
        let (future, slot, ends) = settling();
        slot.fill(7);
        drop(future);
        assert_eq!((ends.leaked.get(), ends.dropped.get()), (0, 1));
    }
}
