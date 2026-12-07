//! What the worker's answer comes to.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use platform::worker::{Payload, WorkerError};

use super::super::document::{Document, FAILED, TIMED_OUT, read};
use super::stand_in::reply;

/// With no bridge or timer to wait for, the answer is read at once.
fn after(
    last: &Document,
    wanted: bool,
    answer: Result<Payload, WorkerError>,
) -> Option<Result<Document, String>> {
    let mut reading = pin!(read(answer, last, move || wanted));
    match reading
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(read) => read,
        Poll::Pending => Some(Err("still reading".to_owned())),
    }
}

fn first(answer: Result<Payload, WorkerError>) -> Result<Document, String> {
    after(&Document::default(), true, answer).expect("wanted")
}

/// A reply of the one page `svg`.
fn one_page(svg: &str) -> Payload {
    let length = u32::try_from(svg.len()).unwrap().to_le_bytes();
    Payload::bytes([&[1, 0, 0, 0][..], &length, svg.as_bytes(), b"%PDF"].concat())
}

#[test]
fn a_reply_is_its_pages_and_its_pdf() {
    let read = first(Ok(reply(2, b"%PDF"))).expect("a document");
    assert_eq!(read.pages.len(), 2);
    assert_eq!(read.pdf.as_slice(), b"%PDF");
}

#[test]
fn each_ending_has_mains_words() {
    let said = |answer| first(answer).err();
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

/// The host has no sanitiser, so a page with anything in it is an error and
/// never a page: nothing reaches the preview unsanitised.
#[test]
fn a_page_that_cannot_be_sanitised_is_not_shown() {
    assert!(first(Ok(one_page("<svg/>"))).is_err());
}

/// The empty page stands for a sanitised one, which the host cannot make: a
/// second compile that has it again does not ask the sanitiser, and one with
/// another page does.
#[test]
fn a_page_the_last_compile_made_is_not_sanitised_again() {
    let last = first(Ok(one_page(""))).expect("an empty page");
    let again = after(&last, true, Ok(one_page(""))).expect("wanted");
    let again = again.expect("the same page");
    assert!(std::rc::Rc::ptr_eq(&again.pages[0], &last.pages[0]));
    let other = after(&last, true, Ok(one_page("<svg/>"))).expect("wanted");
    assert!(other.is_err());
}

#[test]
fn a_document_no_longer_wanted_is_left() {
    assert!(after(&Document::default(), false, Ok(one_page("<svg/>"))).is_none());
}
