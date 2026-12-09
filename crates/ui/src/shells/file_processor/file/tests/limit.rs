//! The most a file may hold, for a Tool that sets one (#927).

use super::super::run::FileRun;
use super::*;

/// A `FileRun` that takes no file of more than `limit` bytes.
fn mount_limited(limit: Option<u64>) -> (VirtualDom, FileRun<Quality>) {
    #[derive(Clone, Default)]
    struct Taken(Rc<Cell<Option<FileRun<Quality>>>>);
    let taken = Taken::default();
    let mut vdom = VirtualDom::new_with_props(
        |limit: Option<u64>| {
            let run = use_file_run(&tool(), limit);
            use_context::<Taken>().0.set(Some(run));
            rsx! {}
        },
        limit,
    )
    .with_root_context(taken.clone());
    vdom.rebuild_in_place();
    let run = taken.0.get().unwrap();
    (vdom, run)
}

#[test]
fn a_file_over_the_limit_is_never_read_and_one_at_it_is() {
    let (vdom, mut run) = mount_limited(Some(1000));
    vdom.in_runtime(|| {
        assert!(run.ask("big.png", "image/png", 1001).is_none());
        assert!(run.ask("edge.png", "image/png", 1000).is_some());
        assert!(run.ask("small.png", "image/png", 1).is_some());
    });
}

/// A refusal leaves what is shown as it was: it asks for no ticket, so the file
/// being read, or the image on show, is not made stale by it.
#[test]
fn a_file_that_is_refused_does_not_make_the_one_being_read_stale() {
    let (vdom, mut run) = mount_limited(Some(10));
    vdom.in_runtime(|| {
        let ticket = run.ask("a.png", "image/png", 5).unwrap();
        assert!(run.ask("big.png", "image/png", 11).is_none());
        let next = run.ask("b.png", "image/png", 5).unwrap();
        assert_eq!(next, ticket + 1, "the refused file took no ticket");
    });
}

#[test]
fn without_a_limit_no_size_is_refused() {
    let (vdom, mut run) = mount_limited(None);
    vdom.in_runtime(|| {
        assert!(run.ask("huge.png", "image/png", u64::MAX).is_some());
    });
}
