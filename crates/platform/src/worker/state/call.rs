//! One call's reply: the cell the state machine settles, and the future that
//! reads it.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::task::{Context, Poll, Waker};

use super::{Core, Host, Inner};
use crate::worker::{Payload, WorkerError};

pub(super) type Outcome = Result<Payload, WorkerError>;
#[derive(Default)]
pub(super) struct Slot {
    pub(super) outcome: Option<Outcome>,
    pub(super) waker: Option<Waker>,
}

pub(super) type Shared = Rc<RefCell<Slot>>;

/// A call's reply. Dropping it unfinished forgets the call.
pub(in crate::worker) struct Call<H: Host> {
    pub(super) slot: Shared,
    /// The bridge and the id while the call is in flight.
    pub(super) link: Option<(Weak<RefCell<Inner<H>>>, u32)>,
}

impl<H: Host> Unpin for Call<H> {}

impl<H: Host> Future for Call<H> {
    type Output = Outcome;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Outcome> {
        // A waker's clone and drop are user code that may call the bridge, which
        // borrows the slot: the clone is made before the borrow, and the old
        // waker is dropped after it. A drop that ends this call finds the new
        // waker and wakes it.
        let waker = context.waker().clone();
        let (outcome, old) = {
            let mut slot = self.slot.borrow_mut();
            match slot.outcome.take() {
                Some(outcome) => (Some(outcome), None),
                None => (None, slot.waker.replace(waker)),
            }
        };
        drop(old);
        match outcome {
            Some(outcome) => {
                self.link = None;
                Poll::Ready(outcome)
            }
            None => Poll::Pending,
        }
    }
}

impl<H: Host> Drop for Call<H> {
    fn drop(&mut self) {
        if let Some((inner, id)) = self.link.take()
            && let Some(inner) = inner.upgrade()
        {
            Core(inner).forget(id, &self.slot);
        }
    }
}
