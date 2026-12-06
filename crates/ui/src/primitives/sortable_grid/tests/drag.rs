//! Where each card is shown while one is dragged.

use super::super::drag::Drag;
use super::super::layout::Arrow;
use super::{ids, six};

fn keyboard(active: usize) -> Drag {
    Drag::by_keyboard(ids(6), six(), active)
}

#[test]
fn a_drag_begins_over_its_own_card_and_nothing_shifts() {
    let drag = keyboard(1);
    assert_eq!(drag.over, 1);
    for index in 0..6 {
        assert_eq!(drag.offset(index), (0.0, 0.0));
    }
}

#[test]
fn the_keyboard_card_takes_the_place_it_is_over_and_the_cards_between_make_room() {
    let mut drag = keyboard(0);
    assert!(drag.key_to(Arrow::Right));
    assert!(drag.key_to(Arrow::Right));
    assert_eq!(drag.over, 2);
    // The held card sits in the third place; the second and third each move one
    // place back; the rest stay.
    assert_eq!(drag.offset(0), (220.0, 0.0));
    assert_eq!(drag.offset(1), (-110.0, 0.0));
    assert_eq!(drag.offset(2), (-110.0, 0.0));
    assert_eq!(drag.offset(3), (0.0, 0.0));
}

#[test]
fn moving_back_the_cards_make_room_the_other_way() {
    let mut drag = keyboard(4);
    assert!(drag.key_to(Arrow::Left));
    assert!(drag.key_to(Arrow::Up));
    assert_eq!(drag.over, 0);
    assert_eq!(drag.offset(4), (-110.0, -110.0));
    for index in 0..4 {
        assert_ne!(drag.offset(index), (0.0, 0.0), "card {index} makes room");
    }
    assert_eq!(drag.offset(0), (110.0, 0.0));
    assert_eq!(drag.offset(2), (-220.0, 110.0));
    assert_eq!(drag.offset(5), (0.0, 0.0));
}

#[test]
fn a_key_that_goes_nowhere_changes_nothing() {
    let mut drag = keyboard(2);
    assert!(!drag.key_to(Arrow::Right));
    assert!(!drag.key_to(Arrow::Up));
    assert_eq!(drag.over, 2);
}

#[test]
fn a_pointer_card_follows_the_pointer_and_is_over_the_nearest_centre() {
    let mut drag = Drag::by_pointer(ids(6), six(), 0, (50.0, 50.0), (51.0, 50.0));
    assert_eq!(drag.over, 0);
    assert_eq!(drag.offset(0), (1.0, 0.0));
    assert!(drag.pointer_to((165.0, 52.0)));
    assert_eq!(drag.over, 1);
    assert_eq!(drag.offset(0), (115.0, 2.0));
    assert_eq!(drag.offset(1), (-110.0, 0.0));
    // The pointer comes back: the card is over its own place again.
    assert!(drag.pointer_to((50.0, 50.0)));
    assert_eq!(drag.over, 0);
    assert_eq!(drag.offset(1), (0.0, 0.0));
}

#[test]
fn it_is_the_dragged_cards_centre_that_counts_and_not_the_pointer() {
    // The pointer took the card by its corner, 40 px left of its centre, and is
    // still on the first card when the card's centre has passed the middle.
    let mut drag = Drag::by_pointer(ids(6), six(), 0, (10.0, 10.0), (11.0, 10.0));
    assert!(!drag.pointer_to((60.0, 10.0)));
    assert!(drag.pointer_to((70.0, 10.0)));
    assert_eq!(drag.over, 1);
}

#[test]
fn a_card_that_is_not_in_the_list_shifts_by_nothing() {
    let drag = keyboard(0);
    assert_eq!(drag.offset(40), (0.0, 0.0));
}
