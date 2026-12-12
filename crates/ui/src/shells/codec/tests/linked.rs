//! A mode the page's link names (`main`'s `?mode=`): it wins over the saved
//! mode for the one opening, and is saved only if the user switches to it.

use super::*;

/// The page's link names `mode` from here on in this test, or none.
fn link(mode: Option<&str>) {
    LINKED.with_borrow_mut(|linked| *linked = mode.map(str::to_owned));
}

#[test]
fn a_linked_mode_wins_over_the_saved_one_and_writes_nothing() {
    let store = saved(&[
        (MODE_KEY, r#""down""#),
        (SOURCE_KEYS[0], r#""Linked TEXT""#),
        (SOURCE_KEYS[1], r#""not shown""#),
    ]);
    let before = store.snapshot();
    link(Some("up"));
    let (vdom, codec) = mount(SAVING);
    vdom.in_runtime(|| {
        assert_eq!(codec.mode(), 0);
        assert_eq!(codec.source(), "Linked TEXT");
        assert_eq!(codec.output(), Ok(Rc::from("LINKED TEXT")));
    });
    assert_eq!(store.snapshot(), before, "opening wrote something");
}

#[test]
fn a_linked_mode_wins_for_that_opening_only() {
    let store = saved(&[(MODE_KEY, r#""down""#)]);
    link(Some("up"));
    let (vdom, codec) = mount(SAVING);
    vdom.in_runtime(|| assert_eq!(codec.mode(), 0));

    link(None);
    let (vdom, codec) = mount(SAVING);
    vdom.in_runtime(|| assert_eq!(codec.mode(), 1));
    assert_eq!(store.snapshot()[MODE_KEY], r#""down""#);
}

#[test]
fn a_linked_mode_is_saved_once_the_user_switches_to_a_mode() {
    let store = saved(&[]);
    link(Some("down"));
    let (vdom, mut codec) = mount(SAVING);
    assert!(store.snapshot().is_empty(), "opening wrote something");
    vdom.in_runtime(|| {
        assert_eq!(codec.mode(), 1);
        codec.switch(0);
        assert_eq!(codec.mode(), 0);
    });
    assert_eq!(store.snapshot()[MODE_KEY], r#""up""#);
    vdom.in_runtime(|| codec.switch(1));
    assert_eq!(store.snapshot()[MODE_KEY], r#""down""#);
}

/// `findMode` matches the key exactly, so a name that is not a mode's key
/// leaves the opening to the saved mode.
#[test]
fn a_link_that_names_no_mode_opens_the_saved_one() {
    for name in ["", "UP", " up", "up ", "sideways", "0", "up&down"] {
        let store = saved(&[(MODE_KEY, r#""down""#)]);
        link(Some(name));
        let (vdom, codec) = mount(SAVING);
        vdom.in_runtime(|| assert_eq!(codec.mode(), 1, "{name:?}"));
        store.remove(MODE_KEY).unwrap();
    }
}

#[test]
fn a_link_that_names_no_mode_opens_the_first_with_nothing_saved() {
    let store = saved(&[]);
    link(Some("sideways"));
    let (vdom, codec) = mount(SAVING);
    vdom.in_runtime(|| assert_eq!(codec.mode(), 0));
    assert!(store.snapshot().is_empty(), "opening wrote something");
}

#[test]
fn a_linked_mode_opens_a_tool_that_saves_no_source_empty() {
    saved(&[(SOURCE_KEYS[0], r#""not mine""#)]);
    link(Some("down"));
    let (vdom, codec) = mount(SECRET);
    vdom.in_runtime(|| {
        assert_eq!(codec.mode(), 1);
        assert_eq!(codec.source(), "");
    });
}
