//! A worker that answers when the test says so, and the replies it gives.

use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use platform::worker::{Payload, WorkerError};

use super::super::compiler::{Answer, Compiler};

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
    fn compile(&self, markdown: String, started: Box<dyn Fn()>) -> Answer {
        let slot = Rc::new(RefCell::new(Slot::default()));
        self.calls.borrow_mut().push(Call {
            markdown,
            started,
            slot: Rc::clone(&slot),
        });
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

    /// As the bridge does: every call in flight ends as cancelled.
    fn stop(&self) {
        self.stops.set(self.stops.get() + 1);
        for call in self.calls.borrow().iter() {
            answer_slot(&call.slot, Err(WorkerError::Cancelled));
        }
    }
}
