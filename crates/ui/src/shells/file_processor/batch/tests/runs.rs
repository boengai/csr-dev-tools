//! Process: file by file, what each comes to, and what a run leaves behind.

use super::super::state::{Outcome, Step};
use super::*;

/// The names of the results, with `None` for a file that failed.
pub(super) fn names(run: BatchRun<Quality>) -> Vec<Option<String>> {
    run.s()
        .results
        .cloned()
        .iter()
        .map(|file| file.made().map(|made| made.name().to_owned()))
        .collect()
}

pub(super) fn process(vdom: &mut VirtualDom, run: BatchRun<Quality>) {
    vdom.in_scope(ScopeId::APP, || run.process_all());
    settle(vdom);
}

pub(super) fn step(vdom: &VirtualDom, run: BatchRun<Quality>) -> Step {
    vdom.in_scope(ScopeId::APP, || run.step())
}

/// `handleRun`: one file at a time, in the order queued, so that only one image
/// is held. The preview's run is dropped, and its image with it.
#[test]
fn a_run_goes_file_by_file_and_says_how_far_it_has_got() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![png("a.png"), png("b.png"), png("c.png")],
    );
    process(&mut vdom, run);
    assert_eq!(step(&vdom, run), Step::Processing);
    // The preview was run 0, and is gone; the run starts with the first file.
    assert_eq!(runs().len(), 2);
    assert_eq!(runs()[1], ("a.png".to_owned(), 80));
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(*run.s().progress.read(), (0, 3));
    });
    answer(1, Ok(webp(10)));
    settle(&mut vdom);
    assert_eq!(
        runs().len(),
        3,
        "the next starts when the one before is done"
    );
    assert_eq!(runs()[2].0, "b.png");
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(*run.s().progress.read(), (1, 3));
    });
    answer(2, Ok(webp(11)));
    settle(&mut vdom);
    answer(3, Ok(webp(12)));
    settle(&mut vdom);
    assert_eq!(step(&vdom, run), Step::Results);
    assert_eq!(
        names(run),
        [
            Some("a.webp".to_owned()),
            Some("b.webp".to_owned()),
            Some("c.webp".to_owned())
        ]
    );
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(run.notices(tool().noun), Vec::<String>::new());
    });
}

/// A file that fails is listed with its reason, and counted in a notice.
#[test]
fn a_file_that_fails_is_listed_and_the_rest_are_made() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![png("a.png"), png("b.png"), png("c.png")],
    );
    process(&mut vdom, run);
    answer(1, Ok(webp(10)));
    settle(&mut vdom);
    answer(2, Err("Unsupported format".to_owned()));
    settle(&mut vdom);
    answer(3, Err(String::new()));
    settle(&mut vdom);
    assert_eq!(step(&vdom, run), Step::Results);
    assert_eq!(names(run), [Some("a.webp".to_owned()), None, None]);
    let reasons: Vec<_> = run
        .s()
        .results
        .cloned()
        .iter()
        .filter_map(|file| match &file.outcome {
            Outcome::Failed(reason) => Some(reason.clone()),
            Outcome::Done(_) => None,
        })
        .collect();
    assert_eq!(
        reasons,
        ["Unsupported format", "Could not process this file"]
    );
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(
            run.notices(tool().noun),
            ["2 images could not be processed and are left out of the download."]
        );
    });
}

#[test]
fn one_file_that_failed_is_said_in_the_singular() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    process(&mut vdom, run);
    answer(1, Ok(webp(10)));
    settle(&mut vdom);
    answer(2, Err("No".to_owned()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(
            run.notices(tool().noun),
            ["1 image could not be processed and is left out of the download."]
        );
    });
}

/// When every file fails there is a toast, and the queue stays for another try.
#[test]
fn when_every_file_fails_the_queue_stays_and_a_toast_says_so() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    process(&mut vdom, run);
    answer(1, Err("No".to_owned()));
    settle(&mut vdom);
    answer(2, Err("No".to_owned()));
    settle(&mut vdom);
    assert_eq!(step(&vdom, run), Step::Queue);
    assert_eq!(queued(&vdom, run), ["a.png", "b.png"]);
    vdom.in_scope(ScopeId::APP, || {
        assert!(run.s().results.cloned().is_empty());
    });
    assert!(texts().contains(&"Squeezing failed".to_owned()));
    // The preview is back for the file previewed.
    assert_eq!(runs().last().map(|(name, _)| name.as_str()), Some("a.png"));
    assert_eq!(runs().len(), 4);
}

/// A file the browser cannot read, and one too large to read, fail by
/// themselves: the Tool is never handed them.
#[test]
fn a_file_that_cannot_be_read_or_is_too_large_fails_alone() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![unreadable("a.png"), png("b.png"), huge("c.png")],
    );
    process(&mut vdom, run);
    // The preview was of the file that cannot be read, so it ran nothing.
    answer(0, Ok(webp(5)));
    settle(&mut vdom);
    assert_eq!(step(&vdom, run), Step::Results);
    let reasons: Vec<_> = run
        .s()
        .results
        .cloned()
        .iter()
        .map(|file| match &file.outcome {
            Outcome::Failed(reason) => reason.clone(),
            Outcome::Done(_) => String::new(),
        })
        .collect();
    assert_eq!(
        reasons,
        [
            "Could not process this file",
            "",
            "Image is too large to process"
        ]
    );
    let given: Vec<_> = runs().into_iter().map(|(name, _)| name).collect();
    assert!(!given.contains(&"a.png".to_owned()) && !given.contains(&"c.png".to_owned()));
}

/// Closing the dialog drops a run that is on: what arrives after is not shown.
#[test]
fn closing_during_a_run_drops_it() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    process(&mut vdom, run);
    vdom.in_scope(ScopeId::APP, || run.reset());
    settle(&mut vdom);
    answer(1, Ok(webp(1)));
    settle(&mut vdom);
    assert_eq!(step(&vdom, run), Step::Queue);
    assert_eq!(queued(&vdom, run), Vec::<String>::new());
    assert_eq!(runs().len(), 2, "the second file was started");
    vdom.in_scope(ScopeId::APP, || {
        assert!(run.s().results.cloned().is_empty());
        assert_eq!(run.controls(), Quality(80));
    });
}

/// "Change settings" leaves the results and returns to the queue, with its
/// preview.
#[test]
fn change_settings_returns_to_the_queue_and_previews_again() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    process(&mut vdom, run);
    answer(1, Ok(webp(1)));
    settle(&mut vdom);
    answer(2, Ok(webp(1)));
    settle(&mut vdom);
    let before = runs().len();
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 12));
        run.back_to_queue();
    });
    settle(&mut vdom);
    assert_eq!(step(&vdom, run), Step::Queue);
    assert_eq!(queued(&vdom, run), ["a.png", "b.png"]);
    assert_eq!(runs().len(), before + 1);
    assert_eq!(runs().last(), Some(&("a.png".to_owned(), 12)));
}
