//! What the pipeline holds, runs and drops.

use super::*;

fn names(processor: &Processor) -> Vec<&'static str> {
    match processor.output() {
        Some(Ok(blocks)) => blocks.iter().map(|block| block.label).collect(),
        other => panic!("no blocks: {other:?}"),
    }
}

#[test]
fn it_opens_with_no_image_and_runs_nothing() {
    let (vdom, processor) = mount();
    vdom.in_runtime(|| {
        assert!(processor.source().is_none());
        assert_eq!(processor.output(), None);
        let (blocks, reason) = processor.shown();
        assert!(blocks.is_empty() && reason.is_none());
    });
    assert_eq!(RUNS.with(Cell::get), 0);
}

/// `main` runs `process` when a file is added.
#[test]
fn an_image_added_is_shown_and_the_tool_runs_on_it() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        processor.show(png("logo.png"));
        assert_eq!(processor.source().unwrap().name(), "logo.png");
        assert_eq!(names(&processor), ["Name", "Size"]);
        let Some(Ok(blocks)) = processor.output() else {
            unreachable!("names read the blocks")
        };
        assert_eq!(blocks[0].value, "logo.png");
        assert_eq!(blocks[1].details.as_deref(), Some("bytes"));
    });
    assert_eq!(RUNS.with(Cell::get), 1);
}

/// A processing error is in the status slot, and the image stays: Choose
/// another is how out of it.
#[test]
fn a_rejection_by_the_tool_keeps_the_image_and_has_no_blocks() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        processor.show(png("bad"));
        assert_eq!(processor.source().unwrap().name(), "bad");
        assert_eq!(
            processor.output().unwrap().unwrap_err(),
            "Nothing to make of this"
        );
        let (blocks, reason) = processor.shown();
        assert!(blocks.is_empty(), "blocks beside a reason read as valid");
        assert_eq!(reason.as_deref(), Some("Nothing to make of this"));
    });
}

#[test]
fn another_image_replaces_the_first_and_runs_the_tool_again() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        processor.show(png("first.png"));
        processor.show(png("second.png"));
        assert_eq!(processor.source().unwrap().name(), "second.png");
        let Some(Ok(blocks)) = processor.output() else {
            unreachable!("the Tool made blocks")
        };
        assert_eq!(blocks[0].value, "second.png");
    });
    assert_eq!(RUNS.with(Cell::get), 2);
}

/// "Closing the dialog drops the files and returns to the upload area."
#[test]
fn closing_drops_the_image_and_its_blocks() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        processor.show(png("logo.png"));
        processor.reset();
        assert!(processor.source().is_none());
        assert_eq!(processor.output(), None);
    });
}

#[test]
fn a_file_the_tool_does_not_accept_is_not_asked_for() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        assert_eq!(processor.ask("notes.txt", "text/plain"), None);
        assert_eq!(processor.ask("a.jpg", "image/jpeg"), None);
        assert_eq!(processor.ask("a.png", "image/png"), Some(1));
        assert_eq!(processor.ask("b.PNG", "IMAGE/PNG"), Some(2));
    });
}

#[test]
fn a_file_rejected_leaves_what_is_shown_as_it_was() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        processor.show(png("logo.png"));
        processor.ask("notes.txt", "text/plain");
        assert_eq!(processor.source().unwrap().name(), "logo.png");
        assert_eq!(names(&processor), ["Name", "Size"]);
    });
}

#[test]
fn an_image_that_arrives_is_shown() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        let ticket = processor.ask("a.png", "image/png").unwrap();
        processor.arrived(ticket, Some(png("a.png")));
        assert_eq!(processor.source().unwrap().name(), "a.png");
    });
}

/// `useStaleSafeAsync`: the newest asked for is the one shown, whichever
/// is read first.
#[test]
fn an_image_read_after_a_newer_one_was_asked_for_is_dropped() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        let first = processor.ask("a.png", "image/png").unwrap();
        let second = processor.ask("b.png", "image/png").unwrap();
        processor.arrived(second, Some(png("b.png")));
        processor.arrived(first, Some(png("a.png")));
        assert_eq!(processor.source().unwrap().name(), "b.png");
    });
    assert_eq!(RUNS.with(Cell::get), 1, "the stale one ran the Tool");
}

#[test]
fn an_image_still_being_read_when_the_dialog_closes_is_dropped() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        let ticket = processor.ask("a.png", "image/png").unwrap();
        processor.reset();
        processor.arrived(ticket, Some(png("a.png")));
        assert!(processor.source().is_none());
        assert_eq!(processor.output(), None);
    });
}

/// A file that cannot be read or decoded is a toast, and the upload area, or the
/// image already there, stays.
#[test]
fn an_image_that_cannot_be_read_changes_nothing() {
    let (vdom, mut processor) = mount();
    vdom.in_runtime(|| {
        let ticket = processor.ask("a.png", "image/png").unwrap();
        processor.arrived(ticket, None);
        assert!(processor.source().is_none());
        processor.show(png("kept.png"));
        let ticket = processor.ask("b.png", "image/png").unwrap();
        processor.arrived(ticket, None);
        assert_eq!(processor.source().unwrap().name(), "kept.png");
    });
}
