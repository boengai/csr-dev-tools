//! The order of a gesture's events, which the browser can reverse.

use super::super::drag::Mode;
use super::super::gesture::{Gesture, Outcome};
use super::super::layout::Arrow;
use super::{ids, six};

/// A gesture with a pointer pressed on card `active` at (50, 50), and the
/// places read.
fn pressed(active: usize) -> Gesture {
    let mut gesture = Gesture::default();
    let (serial, outcome) = gesture
        .press(1, (50.0, 50.0), active, ids(6))
        .expect("a press on an idle grid");
    assert_eq!(outcome, Outcome::Nothing);
    gesture.measured(serial, six());
    gesture
}

fn keyboard(active: usize) -> Gesture {
    let mut gesture = Gesture::default();
    let serial = gesture.begin_key().expect("a key on an idle grid");
    assert_eq!(
        gesture.keyed(serial, ids(6), six(), active),
        Outcome::Picked(active)
    );
    gesture
}

#[test]
fn a_press_moves_nothing_until_it_has_gone_more_than_five_pixels() {
    let mut gesture = pressed(0);
    assert_eq!(gesture.moved(1, (55.0, 50.0), true), Outcome::Nothing);
    assert_eq!(gesture.moved(1, (53.0, 54.0), true), Outcome::Nothing);
    assert!(gesture.mode().is_none());
    assert_eq!(gesture.moved(1, (56.0, 50.0), true), Outcome::Picked(0));
    assert_eq!(gesture.mode(), Some(Mode::Pointer));
}

#[test]
fn a_press_that_is_released_without_a_drag_is_a_click_and_picks_nothing_up() {
    let mut gesture = pressed(0);
    assert_eq!(gesture.released(1), Outcome::Nothing);
    assert!(gesture.is_idle());
    assert_eq!(gesture.moved(1, (200.0, 50.0), true), Outcome::Nothing);
}

#[test]
fn a_press_picks_nothing_up_before_the_places_are_read() {
    let mut gesture = Gesture::default();
    let (serial, _) = gesture.press(1, (50.0, 50.0), 0, ids(6)).unwrap();
    assert_eq!(gesture.moved(1, (90.0, 50.0), true), Outcome::Nothing);
    gesture.measured(serial, six());
    assert_eq!(gesture.moved(1, (91.0, 50.0), true), Outcome::Picked(0));
}

#[test]
fn places_read_for_an_older_press_are_not_taken() {
    let mut gesture = Gesture::default();
    let (old, _) = gesture.press(1, (50.0, 50.0), 0, ids(6)).unwrap();
    gesture.released(1);
    let (new, _) = gesture.press(1, (160.0, 50.0), 1, ids(6)).unwrap();
    gesture.measured(old, six());
    assert_eq!(gesture.moved(1, (200.0, 50.0), true), Outcome::Nothing);
    gesture.measured(new, six());
    assert_eq!(gesture.moved(1, (200.0, 50.0), true), Outcome::Picked(1));
}

#[test]
fn only_the_pointer_that_pressed_moves_the_card() {
    let mut gesture = pressed(0);
    assert_eq!(gesture.moved(2, (200.0, 50.0), true), Outcome::Nothing);
    assert_eq!(gesture.moved(1, (200.0, 50.0), true), Outcome::Picked(0));
    // Once it is up, another pointer's press is not taken.
    assert_eq!(gesture.press(2, (0.0, 0.0), 3, ids(6)), None);
}

#[test]
fn dragging_across_a_card_tells_what_it_is_over_and_a_release_drops_it_there() {
    let mut gesture = pressed(0);
    assert_eq!(gesture.moved(1, (80.0, 50.0), true), Outcome::Picked(0));
    assert_eq!(
        gesture.moved(1, (165.0, 50.0), true),
        Outcome::Over { active: 0, over: 1 }
    );
    // Nothing is told while it stays over the same card.
    assert_eq!(gesture.moved(1, (170.0, 52.0), true), Outcome::Nothing);
    assert_eq!(gesture.released(1), Outcome::Dropped { from: 0, to: 1 });
    assert!(gesture.is_idle());
}

#[test]
fn a_release_over_its_own_place_drops_it_where_it_was() {
    let mut gesture = pressed(2);
    gesture.moved(1, (90.0, 90.0), true);
    assert_eq!(gesture.released(1), Outcome::Dropped { from: 2, to: 2 });
}

#[test]
fn a_cancelled_pointer_gives_up_the_drag() {
    let mut gesture = pressed(0);
    gesture.moved(1, (90.0, 50.0), true);
    assert_eq!(gesture.cancel(), Outcome::Cancelled(0));
    assert!(gesture.is_idle());
    // The pointer that is still down moves nothing now, and its release is nothing.
    assert_eq!(gesture.moved(1, (300.0, 50.0), true), Outcome::Nothing);
    assert_eq!(gesture.released(1), Outcome::Nothing);
}

#[test]
fn the_keyboard_picks_up_moves_and_drops() {
    let mut gesture = keyboard(0);
    assert_eq!(gesture.mode(), Some(Mode::Keyboard));
    assert_eq!(
        gesture.arrow(Arrow::Right),
        Outcome::Over { active: 0, over: 1 }
    );
    assert_eq!(
        gesture.arrow(Arrow::Down),
        Outcome::Over { active: 0, over: 4 }
    );
    // An arrow that goes nowhere is not told.
    assert_eq!(gesture.arrow(Arrow::Down), Outcome::Nothing);
    assert_eq!(gesture.drop_card(), Outcome::Dropped { from: 0, to: 4 });
    assert!(gesture.is_idle());
}

#[test]
fn escape_gives_up_the_keyboards_drag_and_nothing_moves() {
    let mut gesture = keyboard(1);
    gesture.arrow(Arrow::Right);
    assert_eq!(gesture.cancel(), Outcome::Cancelled(1));
    assert_eq!(gesture.drop_card(), Outcome::Nothing);
}

#[test]
fn keys_that_have_no_drag_to_move_do_nothing() {
    let mut gesture = Gesture::default();
    assert_eq!(gesture.arrow(Arrow::Right), Outcome::Nothing);
    assert_eq!(gesture.drop_card(), Outcome::Nothing);
    assert_eq!(gesture.cancel(), Outcome::Nothing);
}

#[test]
fn a_second_key_start_is_not_taken_while_one_is_on() {
    let mut gesture = keyboard(0);
    assert_eq!(gesture.begin_key(), None);
}

#[test]
fn a_key_start_that_is_read_late_is_dropped_if_a_press_came_first() {
    let mut gesture = Gesture::default();
    let serial = gesture.begin_key().unwrap();
    gesture.press(1, (0.0, 0.0), 3, ids(6)).unwrap();
    assert_eq!(gesture.keyed(serial, ids(6), six(), 0), Outcome::Nothing);
}

#[test]
fn a_press_on_a_card_the_keyboard_holds_gives_that_drag_up() {
    let mut gesture = keyboard(0);
    let (_, outcome) = gesture.press(1, (0.0, 0.0), 2, ids(6)).unwrap();
    assert_eq!(outcome, Outcome::Cancelled(0));
    assert!(gesture.mode().is_none());
}

#[test]
fn another_pointer_does_not_move_or_drop_a_card_that_is_being_dragged() {
    let mut gesture = pressed(0);
    gesture.moved(1, (90.0, 50.0), true);
    assert_eq!(gesture.moved(2, (165.0, 50.0), true), Outcome::Nothing);
    assert_eq!(gesture.released(2), Outcome::Nothing);
    assert_eq!(gesture.mode(), Some(Mode::Pointer));
    assert_eq!(gesture.released(1), Outcome::Dropped { from: 0, to: 0 });
}

#[test]
fn a_key_start_whose_handle_lost_focus_before_the_places_were_read_picks_nothing_up() {
    let mut gesture = Gesture::default();
    let serial = gesture.begin_key().unwrap();
    gesture.forget_pending_key();
    assert_eq!(gesture.keyed(serial, ids(6), six(), 0), Outcome::Nothing);
    assert!(gesture.is_idle());
}

#[test]
fn forgetting_a_pending_key_leaves_a_drag_that_is_on_alone() {
    let mut gesture = keyboard(0);
    gesture.forget_pending_key();
    assert_eq!(gesture.mode(), Some(Mode::Keyboard));
}

#[test]
fn a_press_and_a_drag_know_the_cards_they_began_with() {
    let mut gesture = Gesture::default();
    assert_eq!(gesture.ids(), None);
    gesture.press(1, (50.0, 50.0), 0, ids(3)).unwrap();
    assert_eq!(gesture.ids(), Some(ids(3).as_slice()));
    gesture.cancel();
    assert_eq!(gesture.ids(), None);
    let mut dragging = keyboard(0);
    assert_eq!(dragging.ids(), Some(ids(6).as_slice()));
    dragging.drop_card();
    assert_eq!(dragging.ids(), None);
}

#[test]
fn a_pointer_that_moves_with_its_button_up_gives_up_its_own_gesture() {
    let mut pressing = pressed(0);
    assert_eq!(pressing.moved(1, (200.0, 50.0), false), Outcome::Nothing);
    assert!(pressing.is_idle());
    let mut dragging = pressed(0);
    dragging.moved(1, (90.0, 50.0), true);
    assert_eq!(
        dragging.moved(1, (95.0, 50.0), false),
        Outcome::Cancelled(0)
    );
    assert!(dragging.is_idle());
}

#[test]
fn a_hovering_pointer_does_not_touch_another_inputs_drag() {
    let mut by_keyboard = keyboard(1);
    assert_eq!(by_keyboard.moved(1, (10.0, 10.0), false), Outcome::Nothing);
    assert_eq!(by_keyboard.mode(), Some(Mode::Keyboard));
    let mut by_mouse = pressed(0);
    by_mouse.moved(1, (90.0, 50.0), true);
    assert_eq!(by_mouse.moved(2, (10.0, 10.0), false), Outcome::Nothing);
    assert_eq!(by_mouse.mode(), Some(Mode::Pointer));
}
