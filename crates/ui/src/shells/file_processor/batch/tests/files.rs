//! The files of the stand-in queue: whose bytes arrive when a test says so, which
//! cannot be read, and which are too large to be.

use std::cell::RefCell;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use super::super::file::{Candidate, Reader, Reading};
use super::super::load::MAX_FILE_BYTES;

/// A value that arrives when a test says so.
pub(in crate::shells::file_processor::batch) struct Gate<T> {
    value: RefCell<Option<T>>,
    waker: RefCell<Option<Waker>>,
}

impl<T: 'static> Gate<T> {
    pub(super) fn new() -> Rc<Self> {
        Rc::new(Self {
            value: RefCell::new(None),
            waker: RefCell::new(None),
        })
    }

    pub(in crate::shells::file_processor::batch) fn open(&self, value: T) {
        *self.value.borrow_mut() = Some(value);
        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }

    pub(super) async fn wait(self: Rc<Self>) -> T {
        poll_fn(move |cx| {
            if let Some(value) = self.value.take() {
                return Poll::Ready(value);
            }
            *self.waker.borrow_mut() = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }
}

type Bytes = Result<Vec<u8>, platform::Error>;

thread_local! {
    /// The files whose bytes were asked for, in order.
    static READS: RefCell<Vec<(String, Rc<Gate<Bytes>>)>> = const { RefCell::new(Vec::new()) };
}

/// Forgets the files asked for.
pub(super) fn forget() {
    READS.with(|reads| reads.borrow_mut().clear());
}

/// The names of the files whose bytes were asked for, in order.
pub(super) fn reads() -> Vec<String> {
    READS.with(|reads| {
        reads
            .borrow()
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    })
}

/// Gives the `index`th file asked for its bytes.
pub(super) fn arrive(index: usize, bytes: Bytes) {
    let gate = READS.with(|reads| Rc::clone(&reads.borrow()[index].1));
    gate.open(bytes);
}

/// A file whose bytes come when a test says so.
struct Gated(String);

impl Reader for Gated {
    fn read(&self) -> Reading {
        let gate = Gate::new();
        READS.with(|reads| reads.borrow_mut().push((self.0.clone(), Rc::clone(&gate))));
        Box::pin(gate.wait())
    }
}

/// A file read at once, which is a file that cannot be read if it is `None`.
struct Ready(Option<Vec<u8>>);

impl Reader for Ready {
    fn read(&self) -> Reading {
        let bytes = self.0.clone().ok_or(platform::Error::Unsupported);
        Box::pin(std::future::ready(bytes))
    }
}

fn candidate(name: &str, size: u64, mime_type: &str, reader: Rc<dyn Reader>) -> Candidate {
    Candidate {
        reader,
        name: name.to_owned(),
        size,
        mime_type: mime_type.to_owned(),
    }
}

/// A PNG of this name, read at once.
pub(super) fn png(name: &str) -> Candidate {
    candidate(name, 100, "image/png", Rc::new(Ready(Some(vec![1; 100]))))
}

/// A PNG whose bytes come when a test says so.
pub(super) fn gated(name: &str) -> Candidate {
    candidate(name, 100, "image/png", Rc::new(Gated(name.to_owned())))
}

/// A PNG that cannot be read.
pub(super) fn unreadable(name: &str) -> Candidate {
    candidate(name, 100, "image/png", Rc::new(Ready(None)))
}

/// A PNG of more than the shell reads.
pub(super) fn huge(name: &str) -> Candidate {
    candidate(
        name,
        MAX_FILE_BYTES + 1,
        "image/png",
        Rc::new(Ready(Some(vec![1; 100]))),
    )
}

pub(super) fn text_file(name: &str) -> Candidate {
    candidate(name, 10, "text/plain", Rc::new(Ready(Some(vec![1; 10]))))
}
