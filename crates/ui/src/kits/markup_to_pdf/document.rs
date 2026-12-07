//! What a compile's answer comes to: the PDF, and the pages to preview, each
//! sanitised.
//!
//! `DOMPurify` takes some 100 ms for a page full of text, and a long document has
//! dozens. So a page that is as it was in the last compile is not sanitised
//! again (typing near the end of a document leaves the pages before it as they
//! were), and the browser gets a turn before each page that is.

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

/// What one compile made: the pages to preview and the PDF to download.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Document {
    pub(super) pages: Rc<[Rc<SanitizedMarkup>]>,
    /// For each page, the mark of the SVG it was sanitised from.
    marks: Rc<[u64]>,
    pub(super) pdf: PdfBytes,
}

/// What tells one page's SVG from another, without keeping a copy of megabytes.
fn mark(svg: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    svg.hash(&mut hasher);
    hasher.finish()
}

/// The document of the worker's `answer`, or what the status slot says instead.
/// A page that `last` has in the same place is taken from it. `None` if the
/// document is no longer `wanted`.
pub(super) async fn read(
    answer: Result<Payload, WorkerError>,
    last: &Document,
    wanted: impl Fn() -> bool,
) -> Option<Result<Document, String>> {
    let bytes = match answer {
        Ok(Payload::Bytes(bytes)) => bytes,
        // Typst's messages, or the size limit's: the worker's own words.
        Err(WorkerError::Handler(message)) => return Some(Err(message)),
        Err(WorkerError::TimedOut) => return Some(Err(TIMED_OUT.to_owned())),
        Ok(Payload::Text(_)) => return Some(Err(FAILED.to_owned())),
        Err(error) => {
            warn!("the PDF could not be compiled: {error}");
            return Some(Err(FAILED.to_owned()));
        }
    };
    let Some(reply) = reply::read(&bytes) else {
        warn!(
            "the Typst worker answered {} bytes that are no document",
            bytes.len()
        );
        return Some(Err(FAILED.to_owned()));
    };
    let url = platform::bridges::DOMPURIFY.to_string();
    let mut pages = Vec::new();
    let mut marks = Vec::new();
    for (place, svg) in reply.pages.into_iter().enumerate() {
        let mark = mark(svg);
        let kept = last
            .pages
            .get(place)
            .filter(|_| last.marks.get(place) == Some(&mark));
        let page = if let Some(kept) = kept {
            Rc::clone(kept)
        } else {
            browser_turn().await;
            if !wanted() {
                return None;
            }
            match bridges::dompurify::sanitize_typst_page(&url, svg).await {
                Ok(page) => Rc::new(page),
                Err(error) => return Some(Err(error.to_string())),
            }
        };
        pages.push(page);
        marks.push(mark);
    }
    Some(Ok(Document {
        pages: pages.into(),
        marks: marks.into(),
        pdf: PdfBytes::new(reply.pdf.to_vec()),
    }))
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
