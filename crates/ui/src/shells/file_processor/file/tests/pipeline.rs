//! What the pipeline holds, runs and drops.

use dioxus::prelude::*;

use super::super::run::FileRun;
use super::*;
use crate::components::code_field::tests::settle;

fn made_len(run: &FileRun<Quality>) -> Option<usize> {
    run.shown().made().map(|made| made.output().bytes.len())
}

#[test]
fn it_opens_with_no_image_and_runs_nothing() {
    let (mut vdom, run) = mount();
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(run.source().is_none());
        let shown = run.shown();
        assert!(shown.made().is_none() && shown.error(None).is_none() && !shown.pending());
        assert_eq!(run.controls(), Quality(80));
    });
    assert_eq!(runs(), Vec::new());
}

/// `main`'s `startFrom` runs `process` at once with the initial controls, and
/// the result is pending until it arrives.
#[test]
fn a_file_added_runs_at_once_and_is_pending_until_it_arrives() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.start_from(Some(png("a.png")));
        assert!(run.shown().pending());
        assert_eq!(run.source().unwrap().name(), "a.png");
    });
    assert_eq!(runs(), [("a.png".to_owned(), 80)]);
    answer(0, Ok(jpeg(40)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(!run.shown().pending());
        assert_eq!(made_len(&run), Some(40));
    });
}

/// A run for an input a newer one overtook is dropped when it arrives,
/// whichever arrives first, and the newer input stays pending until its own.
#[test]
fn a_run_a_newer_input_overtook_is_dropped() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.start_from(Some(png("a.png")));
        run.start_from(Some(png("b.png")));
    });
    answer(0, Ok(jpeg(1)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(run.shown().pending(), "the newer run is still awaited");
        assert_eq!(made_len(&run), None, "the stale run was shown");
    });
    answer(1, Ok(jpeg(2)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || assert_eq!(made_len(&run), Some(2)));
}

/// What is on show stays while the next run is awaited, as `main`'s `result`
/// does, so the pane dims it instead of emptying.
#[test]
fn the_file_on_show_stays_while_the_next_run_is_awaited() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.start_from(Some(png("a.png"))));
    answer(0, Ok(jpeg(40)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 30));
        assert!(run.shown().pending());
        assert_eq!(made_len(&run), Some(40));
    });
}

/// A change to the controls runs the Tool with the controls as changed, and
/// two changes made before a redraw both hold.
#[test]
fn edits_to_the_controls_compose_and_run_the_tool_again() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.start_from(Some(png("a.png")));
        run.edit(Box::new(|quality| quality.0 += 5));
        run.edit(Box::new(|quality| quality.0 += 5));
        assert_eq!(run.controls(), Quality(90));
    });
    settle(&mut vdom);
    // The host has no timers, so the debounce runs at once.
    assert_eq!(
        runs().last(),
        Some(&("a.png".to_owned(), 90)),
        "{:?}",
        runs()
    );
}

/// A reason is the status slot's, and leaves no file: a file beside it would
/// read as valid.
#[test]
fn a_run_that_fails_is_its_reason_and_leaves_no_file() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.start_from(Some(png("a.png"))));
    answer(0, Ok(jpeg(40)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 1));
    });
    answer(1, Err("Image loading failed".to_owned()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        let shown = run.shown();
        assert!(!shown.pending());
        assert!(shown.made().is_none(), "a file beside a reason");
        assert_eq!(shown.error(None).as_deref(), Some("Image loading failed"));
        assert_eq!(
            shown.error(Some("Compression failed")).as_deref(),
            Some("Compression failed")
        );
    });
}

#[test]
fn a_run_after_a_failure_clears_the_reason() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.start_from(Some(png("a.png"))));
    answer(0, Err("bad".to_owned()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|quality| quality.0 = 2)));
    answer(1, Ok(jpeg(9)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(run.shown().error(None), None);
        assert_eq!(made_len(&run), Some(9));
    });
}

/// "Choose another image keeps the controls" is the Tool's `main` comment's
/// opposite: a new file starts from the initial bag.
#[test]
fn a_new_file_starts_from_the_initial_controls() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.start_from(Some(png("a.png")));
        run.edit(Box::new(|quality| quality.0 = 10));
        run.start_from(Some(png("b.png")));
        assert_eq!(run.controls(), Quality(80));
    });
    settle(&mut vdom);
    assert_eq!(runs().last(), Some(&("b.png".to_owned(), 80)));
}

/// "Closing the dialog drops the files and returns to the upload area", and
/// what a run awaited then comes to is never shown.
#[test]
fn closing_drops_the_file_the_controls_and_the_run_awaited() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.start_from(Some(png("a.png")));
        run.edit(Box::new(|quality| quality.0 = 10));
        run.reset();
        assert!(run.source().is_none());
        assert_eq!(run.controls(), Quality(80));
        assert!(!run.shown().pending());
    });
    // The edit overtook the first run, and the close overtook the edit's.
    answer(0, Ok(jpeg(5)));
    answer(1, Ok(jpeg(6)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(made_len(&run), None, "a file arrived after the close");
        assert!(run.shown().error(None).is_none());
    });
}

/// With no file there is nothing to save, and nothing is named.
#[test]
fn download_without_a_file_does_nothing() {
    let (vdom, run) = mount();
    vdom.in_runtime(|| run.download(|_, _, _| unreachable!("named a file that is not there")));
    assert_eq!(NAMED.with(Cell::get), 0);
}

/// The browser's download is called with the Tool's name for the file, and the
/// host's failure to save is the toast, not a panic.
#[test]
fn download_names_the_file_it_saves() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.start_from(Some(png("a.png"))));
    answer(0, Ok(jpeg(40)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || run.download(super::tool().download_name));
    assert_eq!(NAMED.with(Cell::get), 1);
}
