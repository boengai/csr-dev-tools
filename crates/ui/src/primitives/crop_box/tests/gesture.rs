//! The order of a gesture's events: press, the image's place, moves, release.

use super::super::geometry::{Crop, Drag, Grab};
use super::super::gesture::{Active, Begin, Gesture, Release};

fn active(pointer: i32) -> Active {
    Active {
        pointer,
        drag: Drag::begin((1.0, 2.0), Crop::default(), Grab::Draw),
        origin: (0.0, 0.0),
    }
}

#[test]
fn a_press_then_its_place_then_its_release_ends_the_gesture() {
    let mut gesture = Gesture::default();
    gesture.press(1);
    assert_eq!(gesture.begin(active(1)), Begin::Begun);
    assert!(gesture.of(1).is_some());
    assert_eq!(gesture.release(1), Release::Ended);
    assert!(gesture.of(1).is_none());
}

#[test]
fn a_release_before_the_place_is_known_does_not_let_the_drag_begin() {
    let mut gesture = Gesture::default();
    gesture.press(1);
    assert_eq!(gesture.release(1), Release::BeforeBegin);
    assert_eq!(gesture.begin(active(1)), Begin::Released);
    assert!(gesture.of(1).is_none());
    // Nothing is left to block or move with the next press.
    gesture.press(1);
    assert_eq!(gesture.begin(active(1)), Begin::Begun);
}

#[test]
fn another_pointer_cannot_move_or_release_the_gesture() {
    let mut gesture = Gesture::default();
    gesture.press(1);
    assert_eq!(gesture.begin(active(1)), Begin::Begun);
    assert!(gesture.of(2).is_none());
    assert_eq!(gesture.release(2), Release::Ignored);
    assert!(gesture.of(1).is_some());
    assert_eq!(gesture.release(1), Release::Ended);
}

#[test]
fn a_release_with_no_press_is_ignored() {
    let mut gesture = Gesture::default();
    assert_eq!(gesture.release(1), Release::Ignored);
}

#[test]
fn a_release_is_taken_once() {
    let mut gesture = Gesture::default();
    gesture.press(1);
    assert_eq!(gesture.begin(active(1)), Begin::Begun);
    assert_eq!(gesture.release(1), Release::Ended);
    assert_eq!(gesture.release(1), Release::Ignored);
}

#[test]
fn a_new_press_takes_over_from_a_drag_that_was_never_released() {
    let mut gesture = Gesture::default();
    gesture.press(1);
    assert_eq!(gesture.begin(active(1)), Begin::Begun);
    gesture.press(3);
    assert!(gesture.of(1).is_none());
    // The first press's late place does not begin its drag.
    assert_eq!(gesture.begin(active(1)), Begin::Replaced);
    assert_eq!(gesture.begin(active(3)), Begin::Begun);
}

#[test]
fn only_a_new_crop_with_no_handle_is_drawing() {
    let mut gesture = Gesture::default();
    assert!(!gesture.drawing());
    gesture.press(1);
    assert_eq!(gesture.begin(active(1)), Begin::Begun);
    assert!(gesture.drawing());
    gesture.press(1);
    let moving = Active {
        drag: Drag::begin((1.0, 2.0), Crop::default(), Grab::Move),
        ..active(1)
    };
    assert_eq!(gesture.begin(moving), Begin::Begun);
    assert!(!gesture.drawing());
}
