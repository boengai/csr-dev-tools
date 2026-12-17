//! Many files, files that are not images, files that cannot be read, and the
//! dialog closing under them: none panics or hangs, and a file is held only
//! while it is read.

use super::*;

#[test]
fn files_the_tool_does_not_accept_are_a_toast_and_the_others_are_kept() {
    let (mut vdom, run) = mount();
    add(
        &mut vdom,
        run,
        vec![text_file("notes.txt"), png("a.png"), text_file("b.txt")],
    );
    assert_eq!(queued(&vdom, run), ["a.png"]);
    assert!(texts().contains(&"Skipped files that are not images".to_owned()));
}

#[test]
fn a_pick_of_files_that_are_all_refused_changes_nothing() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![text_file("notes.txt")]);
    assert_eq!(queued(&vdom, run), Vec::<String>::new());
    assert_eq!(runs(), Vec::new());
    assert_eq!(reads(), Vec::<String>::new());
}

#[test]
fn files_of_one_name_are_each_in_the_queue() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![png("a.png"), png("a.png")]);
    add(&mut vdom, run, vec![png("a.png")]);
    vdom.in_scope(ScopeId::APP, || {
        let ids: Vec<_> = run.items().iter().map(|item| item.id).collect();
        assert_eq!(ids, [0, 1, 2]);
    });
}

/// `readSize` for each file as it is added, but one at a time, where `main`
/// starts every decode at once.
#[test]
fn the_queue_reads_one_file_at_a_time() {
    let (mut vdom, run) = mount();
    let files: Vec<_> = (0..300).map(|n| gated(&format!("{n}.png"))).collect();
    add(&mut vdom, run, files);
    // The scan of 0, and the preview of 0.
    assert_eq!(reads(), ["0.png", "0.png"]);
    arrive(0, Ok(vec![1; 100]));
    settle(&mut vdom);
    assert_eq!(
        reads().len(),
        3,
        "the next is read when the one before is done"
    );
    for index in 2..300 {
        arrive(index, Ok(vec![1; 100]));
        settle(&mut vdom);
        assert_eq!(reads().len(), index + 2);
    }
    arrive(300, Ok(vec![1; 100]));
    settle(&mut vdom);
    vdom.in_scope(ScopeId::APP, || {
        assert!(run.items().iter().all(|item| item.dims.is_some()));
        assert!(!*run.s().reading.read());
    });
}

#[test]
fn a_file_that_cannot_be_read_stays_queued_without_a_size() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![unreadable("a.png"), png("b.png")]);
    vdom.in_scope(ScopeId::APP, || {
        let items = run.items();
        assert_eq!(items[0].dims, None);
        assert_eq!(items[1].dims, Some((0, 0)));
    });
}

#[test]
fn a_file_too_large_is_never_read() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![huge("a.png")]);
    assert_eq!(reads(), Vec::<String>::new());
    assert_eq!(queued(&vdom, run), ["a.png"]);
}

#[test]
fn a_file_removed_while_it_is_read_is_dropped_with_what_was_read() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![gated("a.png"), gated("b.png")]);
    vdom.in_scope(ScopeId::APP, || run.remove(0));
    arrive(0, Ok(vec![1; 100]));
    settle(&mut vdom);
    assert_eq!(queued(&vdom, run), ["b.png"]);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(
            run.items()[0].dims,
            None,
            "b is read next, not given a's size"
        );
    });
}

#[test]
fn closing_while_the_queue_is_read_drops_the_read_and_what_is_left() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![gated("a.png"), gated("b.png")]);
    vdom.in_scope(ScopeId::APP, || run.reset());
    settle(&mut vdom);
    arrive(0, Ok(vec![1; 100]));
    settle(&mut vdom);
    assert_eq!(queued(&vdom, run), Vec::<String>::new());
    assert_eq!(reads().len(), 2, "b was never read");
    // A new pick after closing is read afresh.
    add(&mut vdom, run, vec![png("c.png")]);
    vdom.in_scope(ScopeId::APP, || {
        assert_eq!(run.items()[0].dims, Some((0, 0)));
    });
}

#[test]
fn adding_more_while_the_queue_is_read_goes_after_it() {
    let (mut vdom, run) = mount();
    add(&mut vdom, run, vec![gated("a.png")]);
    add(&mut vdom, run, vec![gated("b.png")]);
    assert_eq!(reads(), ["a.png", "a.png"]);
    arrive(0, Ok(vec![1; 100]));
    settle(&mut vdom);
    assert_eq!(reads()[2], "b.png");
}
