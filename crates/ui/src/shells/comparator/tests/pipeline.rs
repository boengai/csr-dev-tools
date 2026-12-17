//! The texts, and the diff they run to.

use std::rc::Rc;

use super::*;

/// What a Tool's opening finds is its texts, and they are compared on the first
/// render: the empty state would flash otherwise.
#[test]
fn texts_that_were_saved_are_restored_and_compared_on_the_first_render() {
    saved(r#"{"original":"a","modified":"b"}"#);
    let (vdom, compare) = mount();
    vdom.in_runtime(|| {
        assert_eq!(compare.original(), "a");
        assert_eq!(compare.modified(), "b");
        assert_eq!(compare.output().unwrap().unwrap().unified, "a>b");
    });
    assert_eq!(computed(), 1);
}

#[test]
fn nothing_saved_is_the_empty_state_and_compares_nothing() {
    let (vdom, compare) = mount();
    vdom.in_runtime(|| {
        assert_eq!(compare.original(), "");
        assert_eq!(compare.modified(), "");
        assert_eq!(compare.output(), Ok(None));
    });
    assert_eq!(computed(), 0);
}

#[test]
fn blank_texts_that_were_saved_are_the_empty_state_too() {
    saved(r#"{"original":" \n","modified":"\t"}"#);
    let (vdom, compare) = mount();
    vdom.in_runtime(|| assert_eq!(compare.output(), Ok(None)));
    assert_eq!(computed(), 0);
}

#[test]
fn typing_in_either_text_compares_them() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        assert_eq!(compare.output().unwrap().unwrap().unified, "a>");
        compare.type_modified("b".to_owned());
        assert_eq!(compare.output().unwrap().unwrap().unified, "a>b");
        assert_eq!(compare.original(), "a");
        assert_eq!(compare.modified(), "b");
    });
}

/// `main`'s `isEmpty`: both texts blank, with `trim` as JavaScript has it.
#[test]
fn both_texts_blank_clear_the_diff_at_once_and_compare_nothing() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        compare.type_modified("b".to_owned());
        assert!(compare.output().unwrap().is_some());
        let before = computed();
        // The first of the two still has the other text to compare with.
        compare.type_original(" \u{feff}\n".to_owned());
        assert_eq!(computed(), before + 1);
        compare.type_modified("\u{a0}".to_owned());
        assert_eq!(compare.output(), Ok(None));
        assert_eq!(computed(), before + 1, "a blank pair is not compared");
    });
}

#[test]
fn one_blank_text_is_still_a_comparison() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_modified("only".to_owned());
        assert_eq!(compare.output().unwrap().unwrap().unified, ">only");
    });
}

/// An input error is the status slot's, and a diff from before it is not left
/// beside it as if it were valid.
#[test]
fn a_comparison_that_fails_is_the_error_and_the_next_good_one_clears_it() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        compare.type_modified("b!!".to_owned());
        assert_eq!(compare.output(), Err("no bangs".to_owned()));
        compare.type_modified("b".to_owned());
        assert_eq!(compare.output().unwrap().unwrap().unified, "a>b");
    });
}

/// The diff is shared: reading it on every keystroke copies none of its rows.
#[test]
fn reading_the_diff_twice_gives_the_same_one() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        let (first, second) = (compare.output(), compare.output());
        assert!(Rc::ptr_eq(
            first.unwrap().as_ref().unwrap(),
            second.unwrap().as_ref().unwrap()
        ));
    });
}

/// A bridge that cannot draw an editor is no input error, but it is why there
/// is no diff.
#[test]
fn a_fault_is_the_error_whatever_the_texts_hold() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        compare.fail("no editor".to_owned());
        assert_eq!(compare.output(), Err("no editor".to_owned()));
        assert_eq!(compare.original(), "a", "the text is still there");
    });
}

/// An editor that never mounted cannot be fixed by typing in the other: the
/// fault stays, and the text typed is kept and saved but not compared.
#[test]
fn a_fault_outlasts_typing_in_the_other_text_and_a_reset() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.fail("no editor".to_owned());
        compare.type_modified("b".to_owned());
        assert_eq!(compare.output(), Err("no editor".to_owned()));
        assert_eq!(compare.modified(), "b");
        compare.type_modified(String::new());
        assert_eq!(compare.output(), Err("no editor".to_owned()));
        compare.reset();
        assert_eq!(compare.output(), Err("no editor".to_owned()));
    });
    assert_eq!(computed(), 0);
}

#[test]
fn reset_clears_both_texts_and_shows_the_empty_state() {
    let (vdom, mut compare) = mount();
    vdom.in_runtime(|| {
        compare.type_original("a".to_owned());
        compare.type_modified("b!!".to_owned());
        compare.reset();
        assert_eq!(compare.original(), "");
        assert_eq!(compare.modified(), "");
        assert_eq!(compare.output(), Ok(None));
    });
}
