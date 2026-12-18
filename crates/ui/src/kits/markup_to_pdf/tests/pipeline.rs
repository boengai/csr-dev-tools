//! Which source is compiled, what ends a compile, and what is shown.

use std::cell::Cell;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Waker};

use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use platform::worker::{Payload, WorkerError};

use super::super::document::{FAILED, TIMED_OUT};
use super::super::pipeline::{Pipeline, use_pipeline};
use super::stand_in::{StandIn, one_page, reply};

#[derive(Clone, Default)]
struct Kept {
    pipeline: Rc<Cell<Option<Pipeline>>>,
    worker: StandIn,
    saved: &'static str,
}

fn app() -> Element {
    let kept = use_context::<Kept>();
    let worker = kept.worker.clone();
    let saved = kept.saved;
    let pipeline = use_pipeline(
        move || saved.to_owned(),
        |source| match source {
            "<bad>" => Err("no Markdown for this".to_owned()),
            "<empty>" => Ok(String::new()),
            _ => Ok(format!("md {source}")),
        },
        move || Rc::new(worker),
    );
    kept.pipeline.set(Some(pipeline));
    rsx! {}
}

struct Mounted {
    dom: VirtualDom,
    pipeline: Pipeline,
    worker: StandIn,
}

impl Mounted {
    fn with_saved(saved: &'static str) -> Self {
        let kept = Kept {
            saved,
            ..Kept::default()
        };
        let mut dom = VirtualDom::new(app).with_root_context(kept.clone());
        dom.rebuild_in_place();
        let mut mounted = Self {
            dom,
            pipeline: kept.pipeline.get().expect("rendered"),
            worker: kept.worker,
        };
        mounted.settle();
        mounted
    }

    /// Lets the effects and tasks that are ready run. The host has no timers, so
    /// a source rests the moment it changes.
    fn settle(&mut self) {
        for _ in 0..16 {
            self.dom.render_immediate(&mut NoOpMutations);
            let mut wait = pin!(self.dom.wait_for_work());
            if wait
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
            {
                break;
            }
        }
        self.dom.render_immediate(&mut NoOpMutations);
    }

    fn type_source(&mut self, source: &str) {
        let pipeline = self.pipeline;
        self.dom.in_runtime(|| pipeline.changed(source));
        self.settle();
    }

    fn answer(&mut self, index: usize, answer: Result<Payload, WorkerError>) {
        self.worker.answer(index, answer);
        self.settle();
    }

    /// The PDF shown, the pages shown, the error and whether a compile is awaited.
    fn shown(&self) -> (Vec<u8>, usize, Option<String>, bool) {
        let pipeline = self.pipeline;
        self.dom.in_runtime(|| {
            let outcome = pipeline.outcome();
            (
                outcome.document.pdf.as_slice().to_vec(),
                outcome.document.pages.len(),
                outcome.error,
                pipeline.pending(),
            )
        })
    }
}

#[test]
fn a_source_is_converted_compiled_and_shown() {
    let mut tool = Mounted::with_saved("");
    assert_eq!(tool.worker.markdowns().len(), 0);
    assert_eq!(tool.shown(), (vec![], 0, None, false));
    tool.type_source("a");
    assert_eq!(tool.worker.markdowns(), ["md a"]);
    assert!(tool.shown().3, "awaited");
    tool.answer(0, Ok(reply(2, b"A")));
    assert_eq!(tool.shown(), (b"A".to_vec(), 2, None, false));
}

#[test]
fn a_saved_source_is_compiled_at_once_and_a_blank_one_is_not() {
    let mut tool = Mounted::with_saved("kept");
    assert_eq!(tool.worker.markdowns(), ["md kept"]);
    tool.answer(0, Ok(reply(1, b"K")));
    assert_eq!(tool.shown(), (b"K".to_vec(), 1, None, false));
    assert_eq!(Mounted::with_saved(" \u{feff}").worker.markdowns().len(), 0);
}

/// #929: a source replaced while the worker loads is never sent to it, so the
/// latest waits for the load only, not for a compile of an older source.
#[test]
fn while_the_worker_loads_only_the_latest_source_is_sent_once_it_has() {
    let mut tool = Mounted::with_saved("");
    tool.worker.load_slowly();
    tool.type_source("a");
    tool.type_source("ab");
    tool.type_source("abc");
    // One load, no call, and nothing has been stopped.
    assert_eq!(tool.worker.loads(), 1);
    assert_eq!(tool.worker.markdowns(), Vec::<String>::new());
    assert_eq!(tool.worker.stops.get(), 0);
    assert_eq!(tool.shown(), (vec![], 0, None, true));
    tool.worker.loaded(0, Ok(()));
    tool.settle();
    // The latest only, and it is the first call: nothing old is compiled first.
    assert_eq!(tool.worker.markdowns(), ["md abc"]);
    tool.answer(0, Ok(reply(1, b"C")));
    assert_eq!(tool.shown(), (b"C".to_vec(), 1, None, false));
    // The worker has loaded: the next source is sent at once, with no new load.
    tool.type_source("d");
    assert_eq!(tool.worker.markdowns(), ["md abc", "md d"]);
    assert_eq!(tool.worker.loads(), 1);
}

#[test]
fn a_source_cleared_while_the_worker_loads_is_never_sent() {
    let mut tool = Mounted::with_saved("");
    tool.worker.load_slowly();
    tool.type_source("a");
    tool.type_source("  ");
    assert_eq!(tool.shown(), (vec![], 0, None, false));
    tool.worker.loaded(0, Ok(()));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), Vec::<String>::new());
    assert_eq!(tool.shown(), (vec![], 0, None, false));
    // The worker is there all the same: the next source is sent with no new load.
    tool.type_source("b");
    assert_eq!(tool.worker.markdowns(), ["md b"]);
    assert_eq!(tool.worker.loads(), 1);
}

#[test]
fn a_worker_that_fails_to_load_is_the_error_of_the_latest_source_and_is_loaded_again() {
    let mut tool = Mounted::with_saved("");
    tool.worker.load_slowly();
    tool.type_source("a");
    tool.type_source("b");
    tool.worker
        .loaded(0, Err(WorkerError::Failed(String::new())));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), Vec::<String>::new());
    assert_eq!(tool.shown(), (vec![], 0, Some(FAILED.to_owned()), false));
    tool.type_source("c");
    assert_eq!(tool.worker.loads(), 2);
    tool.worker.loaded(1, Ok(()));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), ["md c"]);
}

#[test]
fn a_worker_ended_for_a_new_source_is_loaded_again_and_gets_the_latest_only() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.worker.start(0);
    tool.worker.load_slowly();
    tool.type_source("b");
    // `a`'s compile and its worker are ended, and a new worker loads.
    assert_eq!(tool.worker.stops.get(), 1);
    assert_eq!(tool.worker.loads(), 2);
    tool.type_source("c");
    tool.type_source("d");
    assert_eq!(tool.worker.markdowns(), ["md a"]);
    tool.worker.loaded(1, Ok(()));
    tool.settle();
    assert_eq!(tool.worker.markdowns(), ["md a", "md d"]);
    tool.answer(1, Ok(reply(1, b"D")));
    assert_eq!(tool.shown(), (b"D".to_vec(), 1, None, false));
}

#[test]
fn a_compile_that_has_begun_is_stopped_for_a_new_source() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.worker.start(0);
    tool.type_source("b");
    assert_eq!(tool.worker.stops.get(), 1);
    assert_eq!(tool.worker.markdowns(), ["md a", "md b"]);
    // The stopped call's end is not an error.
    assert_eq!(tool.shown(), (vec![], 0, None, true));
    tool.answer(1, Ok(reply(1, b"B")));
    assert_eq!(tool.shown(), (b"B".to_vec(), 1, None, false));
    // A compile that has finished is not stopped by the next source.
    tool.type_source("c");
    assert_eq!(tool.worker.stops.get(), 1);
}

#[test]
fn a_blank_source_stops_the_compile_and_clears_the_output() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.answer(0, Ok(reply(1, b"A")));
    tool.type_source("b");
    tool.worker.start(1);
    tool.type_source("  ");
    assert_eq!(tool.worker.stops.get(), 1);
    assert_eq!(tool.shown(), (vec![], 0, None, false));
    assert_eq!(tool.worker.markdowns(), ["md a", "md b"]);
    // And the next source is compiled.
    tool.type_source("c");
    assert_eq!(tool.worker.markdowns(), ["md a", "md b", "md c"]);
}

#[test]
fn a_source_that_waited_is_not_compiled_once_the_source_is_blank() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.type_source("b");
    tool.type_source("");
    tool.answer(0, Ok(reply(1, b"A")));
    assert_eq!(tool.worker.markdowns(), ["md a"]);
    assert_eq!(tool.shown(), (vec![], 0, None, false));
}

#[test]
fn a_failure_is_the_error_over_the_last_document_until_one_goes_well() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.answer(0, Ok(reply(1, b"A")));
    let failures = [
        (WorkerError::TimedOut, TIMED_OUT),
        (WorkerError::Handler("Typst".to_owned()), "Typst"),
        (WorkerError::Failed(String::new()), FAILED),
    ];
    for (place, (error, said)) in failures.into_iter().enumerate() {
        tool.type_source("x");
        tool.answer(place + 1, Err(error));
        assert_eq!(
            tool.shown(),
            (b"A".to_vec(), 1, Some(said.to_owned()), false)
        );
    }
    tool.type_source("b");
    tool.answer(4, Ok(reply(2, b"B")));
    assert_eq!(tool.shown(), (b"B".to_vec(), 2, None, false));
}

#[test]
fn a_source_with_no_markdown_calls_no_worker() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.worker.start(0);
    tool.type_source("<bad>");
    assert_eq!(tool.worker.stops.get(), 1);
    assert_eq!(
        tool.shown(),
        (vec![], 0, Some("no Markdown for this".to_owned()), false)
    );
    tool.type_source("<empty>");
    assert_eq!(tool.shown(), (vec![], 0, None, false));
    assert_eq!(tool.worker.markdowns(), ["md a"]);
}

#[test]
fn a_waiting_source_that_has_been_changed_is_never_compiled() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.type_source("b");
    // The worker answers after the next change and before that source rests.
    let pipeline = tool.pipeline;
    tool.dom.in_runtime(|| pipeline.changed("c"));
    tool.answer(0, Ok(reply(1, b"a")));
    assert_eq!(tool.worker.markdowns(), ["md a", "md c"]);
}

/// #923: the PDF of a compile whose page cannot be sanitised is its own, and is
/// there to download. The error that hides it is the compile's alone.
#[test]
fn a_page_that_cannot_be_drawn_leaves_the_pdf_and_says_why() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.answer(0, Ok(one_page("<svg/>")));
    assert_eq!(tool.shown(), (b"%PDF".to_vec(), 0, None, false));
    let pipeline = tool.pipeline;
    let undrawn = tool.dom.in_runtime(|| pipeline.outcome().undrawn.is_some());
    assert!(undrawn);
    // The next compile that goes well says nothing of it.
    tool.type_source("b");
    tool.answer(1, Ok(reply(1, b"B")));
    assert_eq!(tool.shown(), (b"B".to_vec(), 1, None, false));
    let undrawn = tool.dom.in_runtime(|| pipeline.outcome().undrawn.is_some());
    assert!(!undrawn);
}
