//! What the shell saves, and what it makes of what it finds (ADR-0032 §4–7).

use std::rc::Rc;

use super::*;
use crate::test_support::stores::Flaky;

fn stored() -> String {
    STORE.with(|store| store.snapshot()[KEY].clone())
}

#[test]
fn typing_saves_both_texts_under_the_key() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        compare.type_modified("b".to_owned());
    });
    assert_eq!(stored(), r#"{"original":"a","modified":"b"}"#);
}

#[test]
fn blank_texts_are_saved_as_typed() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| compare.type_original("  ".to_owned()));
    assert_eq!(stored(), r#"{"original":"  ","modified":""}"#);
}

/// Reset writes at once, not 300 ms on: a reload straight after finds nothing.
#[test]
fn reset_saves_empty_texts_at_once() {
    saved(r#"{"original":"a","modified":"b"}"#);
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| compare.reset());
    assert_eq!(stored(), r#"{"original":"","modified":""}"#);
}

/// A field this version does not know is kept, as a newer or older one wrote it.
#[test]
fn a_field_the_shell_does_not_know_is_kept() {
    saved(r#"{"original":"a","modified":"b","extra":[1]}"#);
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| compare.type_original("c".to_owned()));
    let value: serde_json::Value = serde_json::from_str(&stored()).unwrap();
    assert_eq!(value["original"], "c");
    assert_eq!(value["modified"], "b");
    assert_eq!(value["extra"], serde_json::json!([1]));
}

/// The #38 goldens: what a saved value of each shape opens as, and that
/// opening writes nothing.
#[test]
fn damaged_values_open_as_what_can_be_read_and_opening_writes_nothing() {
    let cases = [
        (r#"{"original":"a","modified":"b"}"#, "a", "b"),
        ("{}", "", ""),
        (r#"{"original":"a","modified":null}"#, "a", ""),
        (r#"{"original":7,"modified":"b"}"#, "", "b"),
        (r#"["a","b"]"#, "", ""),
        ("not json", "", ""),
    ];
    for (text, original, modified) in cases {
        let store = saved(text);
        let (vdom, compare) = mount();
        vdom.in_runtime(|| {
            assert_eq!(compare.original(), original, "{text}");
            assert_eq!(compare.modified(), modified, "{text}");
        });
        assert_eq!(store.snapshot()[KEY], text, "opening wrote to {text}");
    }
}

#[test]
fn opening_with_nothing_saved_writes_nothing() {
    let (_vdom, _compare) = mount();
    assert!(STORE.with(|store| store.snapshot()).is_empty());
}

/// Leaving the page (the Tool unmounting) saves what was typed.
#[test]
fn a_store_that_refuses_writes_does_not_stop_the_tool_and_is_tried_again_on_close() {
    let store = Rc::new(Flaky::failing());
    thread_local! {
        static FLAKY: std::cell::RefCell<Option<Rc<Flaky>>> = const { std::cell::RefCell::new(None) };
    }
    FLAKY.with_borrow_mut(|flaky| *flaky = Some(store.clone()));
    let (vdom, mut compare) = mount_in(|key| open(FLAKY.with_borrow(|f| f.clone().unwrap()), key));
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        compare.type_modified("b".to_owned());
        // The Tool keeps working on the texts in memory.
        assert_eq!(compare.output().unwrap().unwrap().unified, "a>b");
    });
    assert!(store.inner.snapshot().is_empty());
    store.failing.set(false);
    drop(vdom);
    assert_eq!(
        store.inner.snapshot()[KEY],
        r#"{"original":"a","modified":"b"}"#
    );
}
