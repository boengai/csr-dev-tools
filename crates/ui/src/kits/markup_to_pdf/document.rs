//! What a compile's answer comes to: the PDF, and the pages to preview, each
//! sanitised.
//!
//! `DOMPurify` takes some 40 ms for a page full of text, and a long document has
//! dozens. So the PDF is shown as soon as the answer is read, and each page as it
//! is sanitised, in order, with the browser getting a turn before each (#923): a
//! long document's Download does not wait for its last page, and nor does its
//! first page. A page that is as it was in the last compile is not sanitised
//! again (typing near the end of a document leaves the pages before it as they
//! were).

use std::cell::RefCell;
use std::future::poll_fn;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::task::{Poll, Waker};
use std::time::Duration;

use bridges::SanitizedMarkup;
use dioxus::logger::tracing::warn;
use platform::timers::Timeout;
use platform::worker::{Payload, WorkerError};

use super::reply;
use crate::kits::sortable_pdf::PdfBytes;

/// `main`'s words for a compile that ran out of time.
pub(super) const TIMED_OUT: &str = "PDF compile timed out. Simplify the document and try again.";

/// `main`'s `errorFallback`, for a failure that has no words of its own.
pub(super) const FAILED: &str = "Failed to render PDF";

/// What the compiles so far have made: the pages to preview and the PDF to
/// download. While a compile's pages are sanitised, a page that is not yet is the
/// last compile's, so the preview is always whole pages.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Document {
    pub(super) pages: Rc<[Rc<SanitizedMarkup>]>,
    /// For each page, the mark of the SVG it was sanitised from.
    marks: Rc<[u64]>,
    pub(super) pdf: PdfBytes,
}

impl Document {
    /// This document with `pdf`, and the pages as they are.
    fn with_pdf(&self, pdf: PdfBytes) -> Self {
        Self {
            pdf,
            ..self.clone()
        }
    }

    /// This document with `page`, made from the SVG marked `mark`, in place
    /// `place`, which is a page of the document or the one after its last.
    fn with_page(&self, place: usize, page: Rc<SanitizedMarkup>, mark: u64) -> Self {
        let mut pages = self.pages.to_vec();
        let mut marks = self.marks.to_vec();
        if place < pages.len() {
            pages[place] = page;
            marks[place] = mark;
        } else {
            pages.push(page);
            marks.push(mark);
        }
        Self {
            pages: pages.into(),
            marks: marks.into(),
            pdf: self.pdf.clone(),
        }
    }

    /// This document with no pages after the first `count`.
    fn with_pages_up_to(&self, count: usize) -> Self {
        Self {
            pages: self.pages.iter().take(count).cloned().collect(),
            marks: self.marks.iter().take(count).copied().collect(),
            pdf: self.pdf.clone(),
        }
    }
}

/// What tells one page's SVG from another, without keeping a copy of megabytes.
fn mark(svg: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    svg.hash(&mut hasher);
    hasher.finish()
}

/// How reading a compile's answer ended.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Reading {
    /// The document is no longer wanted: its source has changed.
    Gone,
    /// The compile failed, for these words. Nothing of it was shown.
    Refused(String),
    /// The PDF was made, and shown, but a page could not be sanitised, for these
    /// words: the preview cannot be drawn, and the PDF is still the source's.
    Undrawn(String),
    /// The PDF and every page were shown.
    Done,
}

/// Reads the worker's `answer`, and calls `show` with the document of `last` and
/// the PDF at once, and again with each page as it is sanitised, and when the
/// document has fewer pages than `last`. A page that `last` has in the same place
/// is taken from it.
pub(super) async fn read(
    answer: Result<Payload, WorkerError>,
    last: &Document,
    wanted: impl Fn() -> bool,
    mut show: impl FnMut(Document),
) -> Reading {
    let bytes = match answer {
        Ok(Payload::Bytes(bytes)) => bytes,
        // Typst's messages, or the size limit's: the worker's own words.
        Err(WorkerError::Handler(message)) => return Reading::Refused(message),
        Err(WorkerError::TimedOut) => return Reading::Refused(TIMED_OUT.to_owned()),
        Ok(Payload::Text(_)) => return Reading::Refused(FAILED.to_owned()),
        Err(error) => {
            warn!("the PDF could not be compiled: {error}");
            return Reading::Refused(FAILED.to_owned());
        }
    };
    let Some(reply) = reply::read(&bytes) else {
        warn!(
            "the Typst worker answered {} bytes that are no document",
            bytes.len()
        );
        return Reading::Refused(FAILED.to_owned());
    };
    let url = platform::bridges::DOMPURIFY.to_string();
    let count = reply.pages.len();
    let mut document = last.with_pdf(PdfBytes::new(reply.pdf.to_vec()));
    show(document.clone());
    for (place, svg) in reply.pages.into_iter().enumerate() {
        let mark = mark(svg);
        if document.marks.get(place) == Some(&mark) {
            continue;
        }
        browser_turn().await;
        if !wanted() {
            return Reading::Gone;
        }
        match bridges::dompurify::sanitize_typst_page(&url, svg).await {
            Ok(page) => document = document.with_page(place, Rc::new(page), mark),
            Err(error) => return Reading::Undrawn(error.to_string()),
        }
        // The source may have changed while the sanitiser worked.
        if !wanted() {
            return Reading::Gone;
        }
        show(document.clone());
    }
    if document.pages.len() > count {
        show(document.with_pages_up_to(count));
    }
    Reading::Done
}

/// Lets the browser take input and paint before the work goes on. The host has
/// no timers, and goes straight on.
async fn browser_turn() {
    let turn = Rc::new(RefCell::new((false, None::<Waker>)));
    let had = Rc::clone(&turn);
    let timer = Timeout::start(Duration::ZERO, move || {
        let waker = {
            let mut turn = had.borrow_mut();
            turn.0 = true;
            turn.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    });
    if timer.is_err() {
        return;
    }
    poll_fn(|context| {
        let mut turn = turn.borrow_mut();
        if turn.0 {
            Poll::Ready(())
        } else {
            turn.1 = Some(context.waker().clone());
            Poll::Pending
        }
    })
    .await;
}
