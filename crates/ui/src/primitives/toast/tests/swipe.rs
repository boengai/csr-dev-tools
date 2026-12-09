//! A drag on a toast, sent to the toast's own listeners as a browser would
//! send it (#394). The gesture's rules are tested in `swipe/tests.rs`: these
//! show that a toast hears the pointer, and what comes of it.

use dioxus::core::ElementId;
use dioxus::html::input_data::MouseButton;

use super::events::{Sent, listener, send_with};
use super::*;

/// The listeners of the toast drawn by `edits`.
struct Listeners {
    down: ElementId,
    moved: ElementId,
    up: ElementId,
    cancel: ElementId,
    leave: ElementId,
}

fn listeners(edits: &[Mutation]) -> Listeners {
    let find = |name| listener(edits, name).unwrap_or_else(|| panic!("no {name} listener"));
    Listeners {
        down: find("pointerdown"),
        moved: find("pointermove"),
        up: find("pointerup"),
        cancel: find("pointercancel"),
        leave: find("pointerleave"),
    }
}

fn leaving(dom: &VirtualDom) -> bool {
    dom.in_scope(ScopeId::APP, || {
        BOARD.read().newest_first().all(|toast| toast.leaving)
    })
}

/// A toast in an open dialog, with its listeners.
fn toast_in_a_modal() -> (VirtualDom, Listeners) {
    let (mut dom, _owner, _browser) = open_dialog();
    let edits = toast_in(&mut dom, "Copied to clipboard");
    let listeners = listeners(&edits);
    assert!(!leaving(&dom));
    (dom, listeners)
}

fn at(x: f64, touch: bool) -> Sent {
    Sent {
        at: (x, 40.0),
        touch,
        button: Some(MouseButton::Primary),
        held: true,
        ..Sent::default()
    }
}

/// Down at x = 100, to `to`, and up there.
fn drag(dom: &VirtualDom, on: &Listeners, to: f64, touch: bool) {
    send_with(dom, "pointerdown", on.down, at(100.0, touch));
    send_with(dom, "pointermove", on.moved, at(to, touch));
    send_with(dom, "pointerup", on.up, at(to, touch));
}

#[test]
fn a_drag_to_the_right_dismisses_a_toast_in_a_modal() {
    let (dom, on) = toast_in_a_modal();
    drag(&dom, &on, 180.0, false);
    assert!(leaving(&dom));
}

#[test]
fn a_finger_dragged_to_the_right_dismisses_it_too() {
    let (dom, on) = toast_in_a_modal();
    drag(&dom, &on, 180.0, true);
    assert!(leaving(&dom));
}

#[test]
fn a_drag_below_the_threshold_leaves_the_toast() {
    let (dom, on) = toast_in_a_modal();
    drag(&dom, &on, 130.0, false);
    assert!(!leaving(&dom));
}

#[test]
fn a_drag_to_the_left_leaves_the_toast() {
    let (dom, on) = toast_in_a_modal();
    drag(&dom, &on, 20.0, false);
    assert!(!leaving(&dom));
}

#[test]
fn a_toast_is_not_dismissed_before_the_pointer_goes_up() {
    let (dom, on) = toast_in_a_modal();
    send_with(&dom, "pointerdown", on.down, at(100.0, false));
    send_with(&dom, "pointermove", on.moved, at(180.0, false));
    assert!(!leaving(&dom));
}

#[test]
fn a_press_and_a_release_without_a_move_leave_the_toast() {
    let (dom, on) = toast_in_a_modal();
    send_with(&dom, "pointerdown", on.down, at(100.0, false));
    send_with(&dom, "pointerup", on.up, at(100.0, false));
    assert!(!leaving(&dom));
}

#[test]
fn only_the_main_button_and_the_first_pointer_take_the_drag() {
    let (dom, on) = toast_in_a_modal();
    let right_button = Sent {
        button: Some(MouseButton::Secondary),
        ..at(100.0, false)
    };
    send_with(&dom, "pointerdown", on.down, right_button);
    send_with(&dom, "pointermove", on.moved, at(180.0, false));
    send_with(&dom, "pointerup", on.up, at(180.0, false));
    assert!(!leaving(&dom), "a right button");

    let second_finger = Sent {
        primary: false,
        ..at(100.0, true)
    };
    send_with(&dom, "pointerdown", on.down, second_finger);
    send_with(&dom, "pointermove", on.moved, at(180.0, true));
    send_with(&dom, "pointerup", on.up, at(180.0, true));
    assert!(!leaving(&dom), "a second finger");
}

#[test]
fn a_cancelled_pointer_ends_the_drag() {
    let (dom, on) = toast_in_a_modal();
    send_with(&dom, "pointerdown", on.down, at(100.0, true));
    send_with(&dom, "pointermove", on.moved, at(180.0, true));
    send_with(&dom, "pointercancel", on.cancel, at(180.0, true));
    send_with(&dom, "pointerup", on.up, at(180.0, true));
    assert!(!leaving(&dom));
}

/// A swipe is not a pause: the toasts are held while the pointer is over the
/// list, as on `main`, and go on when it leaves (`board/tests/pointer.rs`).
/// The toast that was swiped goes on its way out at once, held or not.
#[test]
fn a_dismissed_toast_leaves_while_the_toasts_are_held() {
    let (dom, on) = toast_in_a_modal();
    dom.in_scope(ScopeId::APP, || BOARD.write().pointer_moved(now()));
    drag(&dom, &on, 180.0, false);
    assert!(leaving(&dom));
}

/// A mouse that went down on the toast and left it before the toast had hold
/// of it, and went up elsewhere, takes no later drag in with it: the press that
/// is left over would count from where it went down.
#[test]
fn a_press_that_left_the_toast_before_the_swipe_started_is_over() {
    let (dom, on) = toast_in_a_modal();
    send_with(&dom, "pointerdown", on.down, at(100.0, false));
    send_with(&dom, "pointerleave", on.leave, at(100.0, false));
    // Released outside, where the toast did not hear it. A new drag begins
    // elsewhere, with the button down, and comes over the toast.
    send_with(&dom, "pointermove", on.moved, at(180.0, false));
    send_with(&dom, "pointerup", on.up, at(180.0, false));
    assert!(!leaving(&dom));
}

/// A swipe that has started holds the pointer, so a pointer that goes up
/// outside the toast is heard by the toast: the leave is not a cancel then,
/// and a browser sends none while it holds the pointer.
#[test]
fn a_finger_that_goes_down_over_a_mouses_swipe_does_not_end_it() {
    let (dom, on) = toast_in_a_modal();
    send_with(&dom, "pointerdown", on.down, at(100.0, false));
    send_with(&dom, "pointermove", on.moved, at(180.0, false));
    let finger = Sent {
        pointer: 2,
        ..at(300.0, true)
    };
    send_with(&dom, "pointerdown", on.down, finger);
    send_with(&dom, "pointerup", on.up, at(180.0, false));
    assert!(leaving(&dom));
}
