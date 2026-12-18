//! A worker that answers when the test says so, and the replies it gives.

use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use platform::worker::{Payload, WorkerError};

use super::super::compiler::{Answer, Compiler, Ready};
use super::super::document::{Document, read};

/// A reply of `pages` empty pages, which need no sanitiser, and `pdf`.
pub(super) fn reply(pages: u32, pdf: &[u8]) -> Payload {
    let mut bytes = pages.to_le_bytes().to_vec();
    for _ in 0..pages {
        bytes.extend(0_u32.to_le_bytes());
    }
    bytes.extend_from_slice(pdf);
    Payload::bytes(bytes)
}

/// A reply of the one page `svg`, and the PDF `%PDF`. The host has no
/// sanitiser, so unless `svg` is empty the page cannot be drawn.
pub(super) fn one_page(svg: &str) -> Payload {
    let length = u32::try_from(svg.len()).unwrap().to_le_bytes();
    Payload::bytes([&[1, 0, 0, 0][..], &length, svg.as_bytes(), b"%PDF"].concat())
}

#[derive(Default)]
struct Slot {
    answer: Option<Result<Payload, WorkerError>>,
    waker: Option<Waker>,
}

struct Call {
    markdown: String,
    started: Box<dyn Fn()>,
    slot: Rc<RefCell<Slot>>,
}

#[derive(Clone, Default)]
pub(super) struct StandIn {
    calls: Rc<RefCell<Vec<Call>>>,
    /// The loads asked for, each an end to answer.
    loads: Rc<RefCell<Vec<Rc<RefCell<Slot>>>>>,
    /// Whether a load waits for the test, as a worker's megabytes of wasm do.
    slow: Rc<Cell<bool>>,
    pub(super) stops: Rc<Cell<usize>>,
}

impl StandIn {
    pub(super) fn markdowns(&self) -> Vec<String> {
        self.calls
            .borrow()
            .iter()
            .map(|call| call.markdown.clone())
            .collect()
    }

    /// The compile of call `index` begins.
    pub(super) fn start(&self, index: usize) {
        (self.calls.borrow()[index].started)();
    }

    pub(super) fn answer(&self, index: usize, answer: Result<Payload, WorkerError>) {
        answer_slot(&self.calls.borrow()[index].slot, answer);
    }

    /// From now on a load ends when the test says so, not at once.
    pub(super) fn load_slowly(&self) {
        self.slow.set(true);
    }

    /// How many times the pipeline asked the worker to be ready.
    pub(super) fn loads(&self) -> usize {
        self.loads.borrow().len()
    }

    /// The load of ask `index` ends.
    pub(super) fn loaded(&self, index: usize, ended: Result<(), WorkerError>) {
        answer_slot(
            &self.loads.borrow()[index],
            ended.map(|()| Payload::text(String::new())),
        );
    }
}

/// The reply that `slot` will hold.
fn waiting(slot: Rc<RefCell<Slot>>) -> Answer {
    Box::pin(poll_fn(move |context| {
        let mut slot = slot.borrow_mut();
        if let Some(answer) = slot.answer.take() {
            Poll::Ready(answer)
        } else {
            slot.waker = Some(context.waker().clone());
            Poll::Pending
        }
    }))
}

fn answer_slot(slot: &RefCell<Slot>, answer: Result<Payload, WorkerError>) {
    let waker = {
        let mut slot = slot.borrow_mut();
        slot.answer = Some(answer);
        slot.waker.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}

impl Compiler for StandIn {
    fn ready(&self) -> Ready {
        let slot = Rc::new(RefCell::new(Slot::default()));
        self.loads.borrow_mut().push(Rc::clone(&slot));
        if !self.slow.get() {
            answer_slot(&slot, Ok(Payload::text(String::new())));
        }
        let end = waiting(slot);
        Box::pin(async move { end.await.map(drop) })
    }

    fn compile(&self, markdown: String, started: Box<dyn Fn()>) -> Answer {
        let slot = Rc::new(RefCell::new(Slot::default()));
        self.calls.borrow_mut().push(Call {
            markdown,
            started,
            slot: Rc::clone(&slot),
        });
        waiting(slot)
    }

    /// As the bridge does: every call in flight ends as cancelled.
    fn stop(&self) {
        self.stops.set(self.stops.get() + 1);
        for call in self.calls.borrow().iter() {
            answer_slot(&call.slot, Err(WorkerError::Cancelled));
        }
        for load in self.loads.borrow().iter() {
            answer_slot(load, Err(WorkerError::Cancelled));
        }
    }
}

/// The document a compile shows first: its PDF, and none of its `pages` yet.
pub(super) fn pdf_first(pages: u32, pdf: &[u8]) -> Document {
    use std::pin::pin;
    use std::task::Context;
    let first = Rc::new(RefCell::new(None));
    let kept = Rc::clone(&first);
    let last = Document::default();
    let mut reading = pin!(read(
        Ok(reply(pages, pdf)),
        &last,
        || true,
        move |document| {
            kept.borrow_mut().get_or_insert(document);
        }
    ));
    assert!(
        reading
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_ready()
    );
    first.take().expect("the PDF is shown")
}
