//! What the worker's answer comes to.

use std::cell::RefCell;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use platform::worker::{Payload, WorkerError};

use super::super::document::{Document, FAILED, Reading, TIMED_OUT, read};
use super::stand_in::{one_page, reply};

/// How an answer was read, and each document it showed on the way.
struct Read {
    reading: Reading,
    shown: Vec<Document>,
}

impl Read {
    /// The document it ended with: the last one shown, or `last`.
    fn document(&self, last: &Document) -> Document {
        self.shown.last().cloned().unwrap_or_else(|| last.clone())
    }
}

/// With no bridge or timer to wait for, the answer is read at once.
fn after(last: &Document, wanted: bool, answer: Result<Payload, WorkerError>) -> Read {
    let shown = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&shown);
    let mut reading = pin!(read(
        answer,
        last,
        move || wanted,
        move |document| kept.borrow_mut().push(document)
    ));
    let Poll::Ready(reading) = reading
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    else {
        panic!("still reading");
    };
    let shown = shown.take();
    Read { reading, shown }
}

fn first(answer: Result<Payload, WorkerError>) -> Read {
    after(&Document::default(), true, answer)
}

#[test]
fn a_reply_is_its_pages_and_its_pdf() {
    let read = first(Ok(reply(2, b"%PDF")));
    assert_eq!(read.reading, Reading::Done);
    let document = read.document(&Document::default());
    assert_eq!(document.pages.len(), 2);
    assert_eq!(document.pdf.as_slice(), b"%PDF");
}

/// #923: the PDF is there before any page is sanitised, and each page is shown
/// as it is, so a long document shows its first page and arms Download at once.
#[test]
fn the_pdf_is_shown_before_the_pages_and_each_page_as_it_is_made() {
    let shown = first(Ok(reply(3, b"%PDF"))).shown;
    let pages: Vec<_> = shown.iter().map(|document| document.pages.len()).collect();
    assert_eq!(pages, [0, 1, 2, 3]);
    assert!(
        shown
            .iter()
            .all(|document| document.pdf.as_slice() == b"%PDF")
    );
}

#[test]
fn each_ending_has_mains_words() {
    let said = |answer| match first(answer) {
        Read {
            reading: Reading::Refused(words),
            shown,
        } => {
            assert!(shown.is_empty(), "nothing of a refused compile is shown");
            Some(words)
        }
        _ => None,
    };
    let typst = "Typst compile failed: maximum show rule depth exceeded";
    assert_eq!(
        said(Err(WorkerError::Handler(typst.to_owned()))),
        Some(typst.to_owned())
    );
    assert_eq!(said(Err(WorkerError::TimedOut)), Some(TIMED_OUT.to_owned()));
    for failed in [
        Err(WorkerError::Failed("RangeError".to_owned())),
        Err(WorkerError::Unsupported),
        Ok(Payload::text("not bytes")),
        Ok(Payload::bytes([1, 0, 0, 0])),
    ] {
        assert_eq!(said(failed), Some(FAILED.to_owned()));
    }
}

/// The host has no sanitiser, so a page with anything in it is never a page:
/// nothing reaches the preview unsanitised. The PDF is the source's all the same,
/// so it is shown, and the reading says the preview could not be drawn.
#[test]
fn a_page_that_cannot_be_sanitised_leaves_the_pdf_and_no_page() {
    let read = first(Ok(one_page("<svg/>")));
    assert!(
        matches!(read.reading, Reading::Undrawn(_)),
        "{read:?}",
        read = read.reading
    );
    let document = read.document(&Document::default());
    assert_eq!(document.pdf.as_slice(), b"%PDF");
    assert!(document.pages.is_empty());
}

/// The empty page stands for a sanitised one, which the host cannot make: a
/// second compile that has it again does not ask the sanitiser, and one with
/// another page does.
#[test]
fn a_page_the_last_compile_made_is_not_sanitised_again() {
    let last = first(Ok(one_page(""))).document(&Document::default());
    let again = after(&last, true, Ok(one_page("")));
    assert_eq!(again.reading, Reading::Done);
    let again = again.document(&last);
    assert!(Rc::ptr_eq(&again.pages[0], &last.pages[0]));
    let other = after(&last, true, Ok(one_page("<svg/>")));
    assert!(matches!(other.reading, Reading::Undrawn(_)));
}

/// While a compile's pages are sanitised, a page it has not reached is the last
/// compile's, and one the new document does not have is cut at the end.
#[test]
fn pages_the_new_document_does_not_have_are_cut_at_the_end() {
    let last = first(Ok(reply(3, b"A"))).document(&Document::default());
    let shorter = after(&last, true, Ok(reply(1, b"B")));
    assert_eq!(shorter.reading, Reading::Done);
    let pages: Vec<_> = shorter
        .shown
        .iter()
        .map(|document| document.pages.len())
        .collect();
    assert_eq!(pages, [3, 1]);
    assert!(
        shorter
            .shown
            .iter()
            .all(|document| document.pdf.as_slice() == b"B")
    );
}

#[test]
fn a_document_no_longer_wanted_is_left() {
    let read = after(&Document::default(), false, Ok(one_page("<svg/>")));
    assert_eq!(read.reading, Reading::Gone);
    assert!(read.document(&Document::default()).pages.is_empty());
}

/// The source may change while the sanitiser works on a page: that page is not
/// shown, and only the PDF, which was shown at once, was (#979).
#[test]
fn a_page_made_after_the_source_changed_is_not_shown() {
    let asked = std::cell::Cell::new(0);
    let shown = RefCell::new(Vec::new());
    let last = Document::default();
    let mut reading = pin!(read(
        Ok(one_page("")),
        &last,
        // Wanted when the page is begun, and not by the time it is made.
        || {
            asked.set(asked.get() + 1);
            asked.get() < 2
        },
        |document| shown.borrow_mut().push(document)
    ));
    let Poll::Ready(reading) = reading
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    else {
        panic!("still reading");
    };
    assert_eq!(reading, Reading::Gone);
    assert_eq!(shown.borrow().len(), 1, "the PDF alone");
}
