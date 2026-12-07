//! A stand-in for the worker bridge: it keeps what it was asked, and a run
//! stays in flight until the test answers it or it is cancelled, as on the
//! bridge.

use std::cell::RefCell;
use std::future::Future;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use platform::worker::{Payload, WorkerError};

use crate::run::Engine;

type Slot = Rc<RefCell<Option<Result<Payload, WorkerError>>>>;

#[derive(Default)]
pub(super) struct Fake {
    log: RefCell<Vec<String>>,
    runs: RefCell<Vec<Slot>>,
}

pub(super) struct Reply(Slot);

impl Future for Reply {
    type Output = Result<Payload, WorkerError>;

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Self::Output> {
        self.0.borrow().clone().map_or(Poll::Pending, Poll::Ready)
    }
}

impl Engine for Fake {
    type Reply = Reply;

    fn has_pending(&self) -> bool {
        self.runs.borrow().iter().any(|run| run.borrow().is_none())
    }

    fn cancel(&self) {
        self.log.borrow_mut().push("cancel".to_owned());
        for run in self.runs.borrow().iter() {
            run.borrow_mut().get_or_insert(Err(WorkerError::Cancelled));
        }
    }

    fn call(&self, request: String) -> Reply {
        self.log.borrow_mut().push(request);
        let slot = Slot::default();
        self.runs.borrow_mut().push(slot.clone());
        Reply(slot)
    }
}

impl Fake {
    /// What was asked, in order: "cancel", or a request's JSON.
    pub(super) fn log(&self) -> Vec<String> {
        self.log.borrow().clone()
    }

    /// Answers the last run, as the worker or the bridge's timeout would.
    pub(super) fn answer(&self, reply: Result<Payload, WorkerError>) {
        if let Some(run) = self.runs.borrow().last() {
            run.borrow_mut().get_or_insert(reply);
        }
    }

    pub(super) fn matches(&self, matches: &str) {
        let json = format!(r#"{{"capped":false,"error":null,"matches":{matches}}}"#);
        self.answer(Ok(Payload::Text(json)));
    }
}

/// What `future` has now, or `None` while it waits.
pub(super) fn ready<T>(future: impl Future<Output = T>) -> Option<T> {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}
