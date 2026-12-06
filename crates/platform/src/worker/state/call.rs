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
        let outcome = self.slot.borrow_mut().outcome.take();
        if let Some(outcome) = outcome {
            self.link = None;
            return Poll::Ready(outcome);
        }
        self.slot.borrow_mut().waker = Some(context.waker().clone());
        Poll::Pending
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
