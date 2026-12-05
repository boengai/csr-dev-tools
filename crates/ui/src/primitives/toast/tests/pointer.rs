//! What the pointer does to the toasts: a toast in a modal takes it, a finger
//! dragged over one keeps moving it, and the region hears it.

use super::*;

/// Whether each toast drawn by `edits` has `touch-action: none` (`touch-none`).
fn takes_no_touch_gesture(edits: &[Mutation]) -> Vec<bool> {
    toast_classes(edits)
        .iter()
        .map(|class| class.split_whitespace().any(|name| name == "touch-none"))
        .collect()
}

/// As Radix's toast root has `touch-action: none`: a finger dragged over a
/// toast in a modal keeps sending `pointermove`, which pauses the toasts, and
/// is not taken for a pan, which would cancel the pointer and pause nothing.
#[test]
fn a_toast_leaves_no_touch_gesture_to_the_browser() {
    let (mut dom, _owner, _browser) = open_dialog();
    let edits = toast_in(&mut dom, "Copied to clipboard");
    assert_eq!(takes_no_touch_gesture(&edits), [true]);
}

/// The region hears the pointer: a move over it pauses every toast and leaving
/// resumes them.
/// What `board/tests/pointer.rs` holds on the board is not reached without
/// these two listeners.
#[test]
fn the_region_pauses_the_toasts_on_a_pointer_move_and_resumes_them_on_leave() {
    let paused = |dom: &VirtualDom| dom.in_scope(ScopeId::APP, || BOARD.read().is_paused());
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    let first = dom.rebuild_to_vec().edits;
    let moved =
        super::events::listener(&first, "pointermove").expect("the region listens for a move");
    let left =
        super::events::listener(&first, "pointerleave").expect("the region listens for a leave");
    let edits = toast_in(&mut dom, "Copied to clipboard");
    assert!(draws_a_toast(&edits, "Copied to clipboard"));
    assert!(!paused(&dom));

    super::events::send(&dom, "pointermove", moved);
    assert!(paused(&dom), "a move over the region holds the toasts");
    settle(&mut dom);
    super::events::send(&dom, "pointermove", moved);
    assert!(paused(&dom), "a second move changes nothing");
    super::events::send(&dom, "pointerleave", left);
    assert!(!paused(&dom), "leaving lets them go on");
}

#[test]
fn a_toast_takes_the_pointer_in_a_modal_and_not_on_the_page() {
    let mut page = VirtualDom::new(|| {
        rsx! {
            Toaster {}
        }
    });
    page.rebuild_in_place();
    let edits = toast_in(&mut page, "Copied to clipboard");
    assert_eq!(takes_the_pointer(&edits), [false], "a click goes under it");

    let (mut dom, _owner, _browser) = open_dialog();
    let edits = toast_in(&mut dom, "Copied to clipboard");
    assert_eq!(
        takes_the_pointer(&edits),
        [true],
        "under it is the backdrop, which would close the modal"
    );
}
