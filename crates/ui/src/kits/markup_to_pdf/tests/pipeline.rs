//! Which source is compiled, what ends a compile, and what is shown.

use platform::worker::WorkerError;

use super::super::document::{FAILED, TIMED_OUT};
use super::mounted::Mounted;
use super::stand_in::{one_page, pdf_first, reply};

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

/// #923, with #1069: Download is armed when the PDF of the source is shown, and not
/// once its last page is sanitised, which for a long document is dozens of pages
/// later; and an edit disarms it again at once, with the PDF still the old one's.
#[test]
fn download_is_armed_when_the_pdf_is_shown_and_disarmed_by_the_next_edit() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    assert!(tool.shown().3, "awaited until the compile lands");

    let pipeline = tool.pipeline;
    let document = pdf_first(30, b"A");
    tool.dom.in_runtime(|| pipeline.show(1, document));
    // The PDF and no page yet: the pages are still being sanitised.
    assert_eq!(tool.shown(), (b"A".to_vec(), 0, None, false));

    tool.type_source("b");
    assert!(tool.shown().3, "an edit disarms it at once");
    assert_eq!(
        tool.shown().0,
        b"A".to_vec(),
        "the PDF is of the old source"
    );
}

/// A document of a source that has been replaced is not shown, and arms nothing.
#[test]
fn a_pdf_of_a_replaced_source_does_not_arm_download() {
    let mut tool = Mounted::with_saved("");
    tool.type_source("a");
    tool.type_source("b");
    let pipeline = tool.pipeline;
    let document = pdf_first(1, b"A");
    tool.dom.in_runtime(|| pipeline.show(1, document));
    assert_eq!(tool.shown(), (vec![], 0, None, true));
}
