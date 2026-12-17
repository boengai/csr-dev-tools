//! What the pipeline holds, runs and drops.

use super::*;

fn files(vdom: &VirtualDom, run: &AssetsRun<Tint>) -> Option<usize> {
    shown(vdom, run).0
}

fn tint(vdom: &VirtualDom, run: &AssetsRun<Tint>) -> Tint {
    vdom.in_scope(ScopeId::APP, || run.controls())
}

#[test]
fn it_opens_with_no_image_and_runs_nothing() {
    let (mut vdom, run) = mount();
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || assert!(run.source().is_none()));
    assert_eq!(shown(&vdom, &run), (None, None, false));
    assert_eq!(tint(&vdom, &run), Tint("red"));
    assert_eq!(runs(), Vec::new());
}

/// `main` runs `process` when a file is added, with the initial controls, and
/// the files come when it is done.
#[test]
fn a_file_added_runs_at_once_and_is_pending_until_it_arrives() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.show(png("a.png")));
    assert_eq!(runs(), [("a.png".to_owned(), "red")]);
    assert_eq!(shown(&vdom, &run), (None, None, true));
    answer(0, Ok(made()));
    settle(&mut vdom);
    assert_eq!(shown(&vdom, &run), (Some(2), None, false));
}

/// A run for an input a newer one overtook is dropped when it arrives, and its
/// work is let go as soon as it is stale.
#[test]
fn a_run_a_newer_input_overtook_is_dropped_and_let_go() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.show(png("a.png"));
        run.show(png("b.png"));
    });
    assert_eq!(holders(0), 1, "the overtaken run is still awaited");
    assert_eq!(holders(1), 2);
    answer(0, Ok(made()));
    settle(&mut vdom);
    assert_eq!(
        shown(&vdom, &run),
        (None, None, true),
        "the stale run showed"
    );
    answer(1, Ok(AssetsOutput::default()));
    settle(&mut vdom);
    assert_eq!(shown(&vdom, &run), (Some(0), None, false));
}

/// What is on show stays while the next run is awaited, as `main`'s `results`
/// does, and its Download ZIP goes.
#[test]
fn the_files_on_show_stay_while_the_next_run_is_awaited() {
    let (mut vdom, run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        let mut run = run;
        run.show(png("a.png"));
    });
    answer(0, Ok(made()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|tint| tint.0 = "blue")));
    assert_eq!(shown(&vdom, &run), (Some(2), None, true));
}

/// A change to the controls runs the Tool with the controls as changed, and
/// two made before a redraw both hold.
#[test]
fn edits_to_the_controls_compose_and_run_the_tool_again() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.show(png("a.png"));
        run.edit(Box::new(|tint| tint.0 = "blue"));
        run.edit(Box::new(|tint| {
            assert_eq!(
                tint.0, "blue",
                "the edit was given the controls as they were"
            );
            tint.0 = "green";
        }));
    });
    settle(&mut vdom);
    assert_eq!(
        runs(),
        [
            ("a.png".to_owned(), "red"),
            ("a.png".to_owned(), "blue"),
            ("a.png".to_owned(), "green")
        ]
    );
    assert_eq!(tint(&vdom, &run), Tint("green"));
}

/// With no file there is nothing to run on.
#[test]
fn a_change_to_the_controls_with_no_file_runs_nothing() {
    let (mut vdom, run) = mount();
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|tint| tint.0 = "blue")));
    settle(&mut vdom);
    assert_eq!(runs(), Vec::new());
    assert_eq!(shown(&vdom, &run), (None, None, false));
}

/// The reason is the status slot's, and leaves no files: files beside it would
/// read as valid. A run after clears it.
#[test]
fn a_run_that_fails_is_its_reason_and_leaves_no_files() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.show(png("a.png")));
    answer(0, Ok(made()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|tint| tint.0 = "blue")));
    answer(1, Err("Image loading failed".to_owned()));
    settle(&mut vdom);
    assert_eq!(
        shown(&vdom, &run),
        (None, Some("Image loading failed".to_owned()), false)
    );
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|tint| tint.0 = "green")));
    assert_eq!(
        shown(&vdom, &run).1,
        None,
        "the reason stayed through a new run"
    );
    answer(2, Ok(made()));
    settle(&mut vdom);
    assert_eq!(shown(&vdom, &run), (Some(2), None, false));
}

/// `main`'s `errorLabel` always wins over the reason, and a reason with no words
/// is `errorFallback`.
#[test]
fn the_status_slot_says_the_label_else_the_reason_else_the_fallback() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || run.show(png("a.png")));
    answer(0, Err(String::new()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        let shown = run.shown();
        assert_eq!(
            shown.error(None).as_deref(),
            Some("Could not process this file")
        );
        assert_eq!(shown.error(Some("Failed")).as_deref(), Some("Failed"));
    });
}

/// "Choose another image keeps the controls", drops what the old image made,
/// and runs again with them.
#[test]
fn a_new_file_keeps_the_controls_and_drops_what_the_old_one_made() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.show(png("a.png"));
        run.edit(Box::new(|tint| tint.0 = "blue"));
    });
    answer(1, Ok(made()));
    settle(&mut vdom);
    assert_eq!(files(&vdom, &run), Some(2));
    vdom.in_scope(ScopeId::APP, || run.show(png("b.png")));
    assert_eq!(shown(&vdom, &run), (None, None, true));
    assert_eq!(runs().last(), Some(&("b.png".to_owned(), "blue")));
    assert_eq!(tint(&vdom, &run), Tint("blue"));
}

/// Closing the dialog drops the file, restores the controls, and what a run
/// awaited then comes to is never shown.
#[test]
fn closing_drops_the_file_the_controls_and_the_run_awaited() {
    let (mut vdom, mut run) = mount();
    vdom.in_scope(ScopeId::APP, || {
        run.show(png("a.png"));
        run.edit(Box::new(|tint| tint.0 = "blue"));
        run.reset();
        assert!(run.source().is_none());
    });
    assert_eq!(tint(&vdom, &run), Tint("red"));
    assert_eq!(shown(&vdom, &run), (None, None, false));
    assert_eq!(
        (holders(0), holders(1)),
        (1, 1),
        "a run is awaited that nobody wants"
    );
    answer(0, Ok(made()));
    answer(1, Ok(made()));
    settle(&mut vdom);
    assert_eq!(
        shown(&vdom, &run),
        (None, None, false),
        "files after the close"
    );
}

/// The Tool says how far it has got, and the Process button shows it. A run that
/// was overtaken says it to nothing, and the number goes with the run.
#[test]
fn progress_is_shown_while_the_run_is_awaited_and_only_for_the_latest() {
    let (mut vdom, run) = mount();
    let progress = |vdom: &VirtualDom| vdom.in_scope(ScopeId::APP, || run.shown().progress);
    let show = |vdom: &VirtualDom, name: &str| {
        let mut run = run;
        vdom.in_scope(ScopeId::APP, || run.show(png(name)));
    };
    show(&vdom, "a.png");
    assert_eq!(progress(&vdom), None);
    report(0, 3, 10);
    assert_eq!(progress(&vdom), Some((3, 10)));
    show(&vdom, "b.png");
    assert_eq!(progress(&vdom), None, "a new run starts from nothing");
    report(0, 9, 10);
    assert_eq!(progress(&vdom), None, "the overtaken run reported");
    report(1, 1, 2);
    assert_eq!(progress(&vdom), Some((1, 2)));
    answer(1, Ok(made()));
    settle(&mut vdom);
    assert_eq!(progress(&vdom), None, "a finished run still has progress");
    report(1, 2, 2);
    assert_eq!(progress(&vdom), None, "a finished run reported");
}

mod slow {
    use super::*;

    /// With a Process button, a file added and a change to the controls wait
    /// for the next press, which runs with the controls as they are.
    #[test]
    fn the_tool_waits_for_the_button() {
        let (mut vdom, mut run) = mount_with(slow_tool());
        vdom.in_scope(ScopeId::APP, || {
            run.show(png("a.png"));
            run.edit(Box::new(|tint| tint.0 = "blue"));
        });
        settle(&mut vdom);
        assert_eq!(runs(), Vec::new());
        assert_eq!(shown(&vdom, &run), (None, None, false));
        vdom.in_scope(ScopeId::APP, || run.press());
        assert_eq!(runs(), [("a.png".to_owned(), "blue")]);
        answer(0, Ok(made()));
        settle(&mut vdom);
        assert_eq!(shown(&vdom, &run), (Some(2), None, false));
    }

    /// `main`'s button is disabled while a run is awaited, and so is its key.
    #[test]
    fn a_press_while_a_run_is_awaited_does_nothing() {
        let (mut vdom, mut run) = mount_with(slow_tool());
        vdom.in_scope(ScopeId::APP, || {
            run.show(png("a.png"));
            run.press();
            run.press();
        });
        assert_eq!(runs().len(), 1);
        answer(0, Ok(made()));
        settle(&mut vdom);
        vdom.in_scope(ScopeId::APP, || run.press());
        assert_eq!(runs().len(), 2);
    }

    #[test]
    fn a_press_with_no_file_does_nothing() {
        let (mut vdom, run) = mount_with(slow_tool());
        vdom.in_scope(ScopeId::APP, || run.press());
        settle(&mut vdom);
        assert_eq!(runs(), Vec::new());
        assert_eq!(shown(&vdom, &run), (None, None, false));
    }

    /// A new file drops what the old one made and waits again.
    #[test]
    fn a_new_file_drops_the_files_and_waits_for_the_button() {
        let (mut vdom, mut run) = mount_with(slow_tool());
        vdom.in_scope(ScopeId::APP, || {
            run.show(png("a.png"));
            run.press();
        });
        answer(0, Ok(made()));
        settle(&mut vdom);
        vdom.in_scope(ScopeId::APP, || run.show(png("b.png")));
        assert_eq!(shown(&vdom, &run), (None, None, false));
        assert_eq!(runs().len(), 1);
    }
}
