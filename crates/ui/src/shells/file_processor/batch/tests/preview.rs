//! The live preview: which file, when it runs, and what a newer run does to an
//! older one.

use super::*;

/// `main`: the first file, previewed at once with the controls as they are.
#[test]
fn a_file_added_is_previewed_at_once() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    assert_eq!(runs(), [("a.png".to_owned(), 80)]);
    vdom.in_scope(ScopeId::APP, || {
        assert!(*run.s().preview.pending.read());
        assert_eq!(run.previewed(), Some(0));
    });
    answer(0, Ok(webp(40)));
    settle(&mut vdom);
    assert_eq!(previewed(&vdom, run), Some(40));
    vdom.in_scope(ScopeId::APP, || {
        assert!(!*run.s().preview.pending.read());
        assert_eq!(run.error(), None);
    });
}

#[test]
fn another_file_picked_is_previewed_at_once() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    vdom.in_scope(ScopeId::APP, || run.select(1));
    settle(&mut vdom);
    assert_eq!(runs(), [("a.png".to_owned(), 80), ("b.png".to_owned(), 80)]);
    // Picking the file already previewed asks for nothing.
    vdom.in_scope(ScopeId::APP, || run.select(1));
    settle(&mut vdom);
    assert_eq!(runs().len(), 2);
}

#[test]
fn a_change_to_the_controls_previews_the_file_again() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    answer(0, Ok(webp(40)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 30));
    });
    settle(&mut vdom);
    assert_eq!(runs(), [("a.png".to_owned(), 80), ("a.png".to_owned(), 30)]);
    // What is on show stays, dimmed, while the next is awaited.
    assert_eq!(previewed(&vdom, run), Some(40));
    vdom.in_scope(ScopeId::APP, || assert!(*run.s().preview.pending.read()));
}

/// A run for a file or controls that a newer one overtook is dropped when it
/// arrives, whichever arrives first.
#[test]
fn a_preview_a_newer_one_overtook_is_dropped() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 30));
    });
    settle(&mut vdom);
    answer(0, Ok(webp(1)));
    settle(&mut vdom);
    assert_eq!(previewed(&vdom, run), None, "the stale run was shown");
    vdom.in_scope(ScopeId::APP, || assert!(*run.s().preview.pending.read()));
    answer(1, Ok(webp(2)));
    settle(&mut vdom);
    assert_eq!(previewed(&vdom, run), Some(2));
}

/// The status slot says why there is no preview, and no file is shown beside
/// the reason.
#[test]
fn a_preview_the_tool_refuses_says_why_and_shows_no_file() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    answer(0, Err("Unsupported format".to_owned()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(
            run.error().as_deref(),
            Some("Preview failed: Unsupported format")
        );
    });
    assert_eq!(previewed(&vdom, run), None);
    // A reason that is empty is `main`'s default one.
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 30));
    });
    settle(&mut vdom);
    answer(1, Err(String::new()));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(
            run.error().as_deref(),
            Some("Preview failed: Could not process this file")
        );
    });
}

#[test]
fn a_file_that_cannot_be_read_says_so_in_the_preview() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![unreadable("a.png")]);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(
            run.error().as_deref(),
            Some("Preview failed: Could not process this file")
        );
    });
    assert_eq!(runs(), Vec::new(), "the Tool was handed no file");
}

/// `canProcess`: with the controls not complete there is no preview, and Process
/// does nothing.
#[test]
fn controls_that_are_not_complete_make_no_preview() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png")]);
    vdom.in_scope(ScopeId::APP, || run.edit(Box::new(|quality| quality.0 = 0)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(!run.ready());
        assert!(!*run.s().preview.pending.read());
        assert_eq!(run.error(), None);
        run.process_all();
    });
    settle(&mut vdom);
    assert_eq!(runs().len(), 1, "only the first preview ran");
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(run.step(), super::super::state::Step::Queue);
    });
    // Complete again, and the preview comes back.
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 50));
    });
    settle(&mut vdom);
    assert_eq!(runs().last(), Some(&("a.png".to_owned(), 50)));
}

/// One image is held for the file previewed: another run on it reads nothing.
#[test]
fn the_file_previewed_is_read_once_for_each_run_on_it() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![gated("a.png")]);
    // The queue's scan and the preview each read it.
    assert_eq!(reads(), ["a.png", "a.png"]);
    arrive(0, Ok(vec![1; 100]));
    arrive(1, Ok(vec![1; 100]));
    settle(&mut vdom);
    answer(0, Ok(webp(40)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        run.edit(Box::new(|quality| quality.0 = 30));
    });
    settle(&mut vdom);
    assert_eq!(runs().len(), 2);
    assert_eq!(reads().len(), 2, "the held image was read again");
}

#[test]
fn removing_the_file_previewed_previews_the_next_and_the_last_clears_it() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("b.png")]);
    answer(0, Ok(webp(40)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || run.remove(0));
    settle(&mut vdom);
    assert_eq!(runs().last(), Some(&("b.png".to_owned(), 80)));
    assert_eq!(
        previewed(&vdom, run),
        Some(40),
        "dimmed until the next comes"
    );
    answer(1, Ok(webp(41)));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || run.remove(1));
    settle(&mut vdom);
    assert_eq!(previewed(&vdom, run), None);
    vdom.in_scope(ScopeId::APP, || {
        assert!(run.items().is_empty());
        assert!(!*run.s().preview.pending.read());
    });
}
