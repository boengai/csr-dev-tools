//! The gesture's rules, which are Radix's (see the module's header).

use super::*;

const MOUSE: Device = Device::Pointer;
const FINGER: Device = Device::Touch;

/// A pointer down at the origin.
fn pressed() -> Swipe {
    let mut swipe = Swipe::default();
    swipe.press(7, (0.0, 0.0));
    swipe
}

/// A pointer that went right by `x` and is still down, then went up.
fn dragged(device: Device, x: f64) -> Released {
    let mut swipe = pressed();
    swipe.moved(7, (x, 0.0), device, true);
    swipe.released(7)
}

#[test]
fn a_drag_over_fifty_pixels_to_the_right_dismisses_the_toast() {
    assert_eq!(dragged(MOUSE, 80.0), Released::Dismiss);
    assert_eq!(dragged(FINGER, 80.0), Released::Dismiss);
}

/// Radix's `deltaX > threshold`: fifty is not enough.
#[test]
fn the_threshold_is_more_than_fifty_pixels() {
    assert_eq!(dragged(MOUSE, 50.0), Released::Left);
    assert_eq!(dragged(MOUSE, 50.5), Released::Dismiss);
    assert_eq!(dragged(FINGER, 50.0), Released::Left);
    assert_eq!(dragged(FINGER, 51.0), Released::Dismiss);
}

#[test]
fn a_short_drag_leaves_the_toast() {
    assert_eq!(dragged(MOUSE, 30.0), Released::Left);
    assert_eq!(dragged(FINGER, 30.0), Released::Left);
}

#[test]
fn a_drag_to_the_left_leaves_the_toast() {
    assert_eq!(dragged(MOUSE, -80.0), Released::Left);
    assert_eq!(dragged(FINGER, -80.0), Released::Left);
}

/// A mouse starts a swipe past 2 px, a finger past 10: exactly that far is
/// not past.
#[test]
fn a_mouse_starts_a_swipe_past_two_pixels_and_a_finger_past_ten() {
    let moved = |device, x| pressed().moved(7, (x, 0.0), device, true);
    assert_eq!(moved(MOUSE, 2.0), Moved::Nothing);
    assert_eq!(moved(MOUSE, 2.5), Moved::Started);
    assert_eq!(moved(FINGER, 5.0), Moved::Nothing);
    assert_eq!(moved(FINGER, 10.0), Moved::Nothing);
    assert_eq!(moved(FINGER, 10.5), Moved::Started);
}

#[test]
fn the_swipe_starts_once() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (20.0, 0.0), MOUSE, true), Moved::Started);
    assert_eq!(swipe.moved(7, (40.0, 0.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.moved(7, (60.0, 0.0), MOUSE, true), Moved::Nothing);
}

/// Radix measures the last position, not the farthest one: a drag taken back
/// under the threshold before it is let go is no dismissal.
#[test]
fn a_drag_taken_back_before_the_release_leaves_the_toast() {
    let mut swipe = pressed();
    swipe.moved(7, (90.0, 0.0), MOUSE, true);
    swipe.moved(7, (20.0, 0.0), MOUSE, true);
    assert_eq!(swipe.released(7), Released::Left);
}

/// Radix clamps the length at nothing, so a drag taken to the left of where
/// it began, and then back over the threshold, counts from where it began.
#[test]
fn a_swipe_that_goes_left_of_where_it_began_counts_from_there() {
    let mut swipe = pressed();
    swipe.moved(7, (10.0, 0.0), MOUSE, true);
    swipe.moved(7, (-30.0, 0.0), MOUSE, true);
    swipe.moved(7, (55.0, 0.0), MOUSE, true);
    assert_eq!(swipe.released(7), Released::Dismiss);
}

/// Radix looks at the length to the right only: a swipe that drifts up or
/// down still dismisses.
#[test]
fn a_drag_that_drifts_up_or_down_still_dismisses() {
    let mut swipe = pressed();
    swipe.moved(7, (30.0, 40.0), MOUSE, true);
    swipe.moved(7, (80.0, -70.0), MOUSE, true);
    assert_eq!(swipe.released(7), Released::Dismiss);
}

/// A press that goes the wrong way first is no swipe, whatever it does next.
#[test]
fn a_press_that_goes_left_first_is_no_swipe() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (-5.0, 0.0), MOUSE, true), Moved::Rejected);
    assert_eq!(swipe.moved(7, (80.0, 0.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.released(7), Released::Left);
}

#[test]
fn a_press_that_goes_up_or_down_first_is_no_swipe() {
    for y in [-5.0, 5.0] {
        let mut swipe = pressed();
        assert_eq!(swipe.moved(7, (0.0, y), MOUSE, true), Moved::Rejected);
        assert_eq!(swipe.moved(7, (80.0, 0.0), MOUSE, true), Moved::Nothing);
        assert_eq!(swipe.released(7), Released::Left);
    }
}

/// A finger is given 10 px before its way counts as wrong.
#[test]
fn a_finger_may_wander_before_it_is_taken_for_going_the_wrong_way() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (0.0, 8.0), FINGER, true), Moved::Nothing);
    assert_eq!(swipe.moved(7, (30.0, 8.0), FINGER, true), Moved::Started);
    assert_eq!(swipe.released(7), Released::Left);

    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (0.0, 11.0), FINGER, true), Moved::Rejected);
    assert_eq!(swipe.moved(7, (80.0, 11.0), FINGER, true), Moved::Nothing);
    assert_eq!(swipe.released(7), Released::Left);
}

#[test]
fn a_mouse_that_moves_two_pixels_or_less_is_still_deciding() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (-2.0, 2.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.moved(7, (80.0, 0.0), MOUSE, true), Moved::Started);
    assert_eq!(swipe.released(7), Released::Dismiss);
}

#[test]
fn a_move_with_nothing_pressed_does_nothing() {
    let mut swipe = Swipe::default();
    assert_eq!(swipe.moved(7, (80.0, 0.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.released(7), Released::Left);
}

/// A press and a release with no move, a click, is no swipe.
#[test]
fn a_press_and_a_release_with_no_move_leaves_the_toast() {
    let mut swipe = pressed();
    assert_eq!(swipe.released(7), Released::Left);
    assert_eq!(swipe.moved(7, (80.0, 0.0), MOUSE, true), Moved::Nothing);
}

/// Radix keeps a press that was let go outside the toast, so a mouse that
/// comes back with no button down could start a swipe. Here a move with
/// nothing held ends the gesture.
#[test]
fn a_move_with_the_button_up_ends_the_gesture() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (1.0, 0.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.moved(7, (80.0, 0.0), MOUSE, false), Moved::Rejected);
    assert_eq!(swipe.moved(7, (90.0, 0.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.released(7), Released::Left);
}

#[test]
fn a_swipe_goes_on_with_its_own_pointer_only() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(8, (80.0, 0.0), FINGER, true), Moved::Nothing);
    assert_eq!(swipe.released(8), Released::Left);
    assert_eq!(swipe.moved(7, (80.0, 0.0), FINGER, true), Moved::Started);
    assert_eq!(
        swipe.released(8),
        Released::Left,
        "another pointer going up"
    );
    assert_eq!(swipe.moved(8, (0.0, 0.0), FINGER, true), Moved::Nothing);
    assert_eq!(swipe.released(7), Released::Dismiss);
}

#[test]
fn a_cancelled_pointer_ends_the_gesture() {
    let mut swipe = pressed();
    swipe.moved(7, (80.0, 0.0), FINGER, true);
    swipe.cancelled(7);
    assert_eq!(swipe.released(7), Released::Left);
    assert_eq!(swipe.moved(7, (90.0, 0.0), FINGER, true), Moved::Nothing);

    let mut swipe = pressed();
    swipe.cancelled(7);
    assert_eq!(swipe.moved(7, (90.0, 0.0), FINGER, true), Moved::Nothing);
}

#[test]
fn another_pointer_cancelling_changes_nothing() {
    let mut swipe = pressed();
    swipe.moved(7, (80.0, 0.0), FINGER, true);
    swipe.cancelled(8);
    assert_eq!(swipe.released(7), Released::Dismiss);

    let mut swipe = pressed();
    swipe.cancelled(8);
    assert_eq!(swipe.moved(7, (80.0, 0.0), FINGER, true), Moved::Started);
}

#[test]
fn a_new_press_starts_over() {
    let mut swipe = pressed();
    swipe.moved(7, (80.0, 0.0), MOUSE, true);
    swipe.press(7, (200.0, 0.0));
    assert_eq!(swipe.released(7), Released::Left);
}

/// The drag is measured from where the pointer went down, not from the
/// origin.
#[test]
fn the_length_is_measured_from_where_the_pointer_went_down() {
    let mut swipe = Swipe::default();
    swipe.press(7, (300.0, 40.0));
    swipe.moved(7, (330.0, 40.0), MOUSE, true);
    assert_eq!(swipe.released(7), Released::Left);

    let mut swipe = Swipe::default();
    swipe.press(7, (300.0, 40.0));
    swipe.moved(7, (360.0, 40.0), MOUSE, true);
    assert_eq!(swipe.released(7), Released::Dismiss);
}

/// A mouse pressed over a finger's swipe does not take it: the finger's lift
/// still dismisses the toast.
#[test]
fn another_pointer_going_down_does_not_take_a_swipe_that_has_started() {
    let mut swipe = pressed();
    swipe.moved(7, (80.0, 0.0), FINGER, true);
    swipe.press(1, (300.0, 0.0));
    assert_eq!(swipe.moved(1, (400.0, 0.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.released(1), Released::Left);
    assert_eq!(swipe.released(7), Released::Dismiss);
}

/// A press that has not become a swipe is given up for another pointer's:
/// the one before may never have gone up where the toast could hear it.
#[test]
fn another_pointer_going_down_takes_a_press_that_is_no_swipe_yet() {
    let mut swipe = pressed();
    swipe.press(1, (300.0, 0.0));
    assert_eq!(swipe.moved(1, (380.0, 0.0), MOUSE, true), Moved::Started);
    assert_eq!(swipe.released(1), Released::Dismiss);
}

/// The same pointer going down again starts over, even from a swipe it began.
#[test]
fn the_same_pointer_going_down_again_starts_over() {
    let mut swipe = pressed();
    swipe.moved(7, (80.0, 0.0), MOUSE, true);
    swipe.press(7, (0.0, 0.0));
    assert_eq!(swipe.moved(7, (20.0, 0.0), MOUSE, true), Moved::Started);
    assert_eq!(swipe.released(7), Released::Left);
}

/// What a move says of a press: it is no swipe, and the toast lets go of the
/// pointer, so that the pointer leaving the list resumes the toasts.
#[test]
fn a_press_that_goes_the_wrong_way_is_rejected_once() {
    for (x, y) in [(-5.0, 0.0), (0.0, 5.0), (0.0, -5.0)] {
        let mut swipe = pressed();
        assert_eq!(swipe.moved(7, (x, y), MOUSE, true), Moved::Rejected);
        assert_eq!(swipe.moved(7, (x, y), MOUSE, true), Moved::Nothing);
    }
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (0.0, 11.0), FINGER, true), Moved::Rejected);
}

#[test]
fn a_move_with_the_button_up_is_rejected() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (1.0, 0.0), MOUSE, false), Moved::Rejected);
    assert_eq!(swipe.moved(7, (1.0, 0.0), MOUSE, false), Moved::Nothing);
}

#[test]
fn a_press_still_deciding_and_a_swipe_are_not_rejected() {
    let mut swipe = pressed();
    assert_eq!(swipe.moved(7, (1.0, 1.0), MOUSE, true), Moved::Nothing);
    assert_eq!(swipe.moved(7, (30.0, 0.0), MOUSE, true), Moved::Started);
    assert_eq!(swipe.moved(7, (-30.0, 90.0), MOUSE, true), Moved::Nothing);
}
