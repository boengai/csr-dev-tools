//! Which card a pointer is nearest to, and where an arrow key goes.

use super::super::layout::{Arrow, closest_center, step};
use super::six;

#[test]
fn the_card_with_the_nearest_centre_is_over() {
    let rects = six();
    assert_eq!(closest_center(&rects, (50.0, 50.0)), Some(0));
    assert_eq!(closest_center(&rects, (170.0, 60.0)), Some(1));
    assert_eq!(closest_center(&rects, (260.0, 170.0)), Some(5));
    // Far outside the grid is over the nearest card, as `closestCenter` is.
    assert_eq!(closest_center(&rects, (-900.0, -900.0)), Some(0));
    assert_eq!(closest_center(&rects, (900.0, 900.0)), Some(5));
}

#[test]
fn a_tie_goes_to_the_first_card() {
    let rects = six();
    // Midway between the centres of the first and the second card.
    assert_eq!(closest_center(&rects, (105.0, 50.0)), Some(0));
    assert_eq!(closest_center(&[], (0.0, 0.0)), None);
}

#[test]
fn an_arrow_goes_to_the_neighbour_that_way() {
    let rects = six();
    let held = |from: usize| rects[from];
    assert_eq!(step(&rects, held(0), 0, Arrow::Right), Some(1));
    assert_eq!(step(&rects, held(1), 1, Arrow::Right), Some(2));
    assert_eq!(step(&rects, held(1), 1, Arrow::Left), Some(0));
    assert_eq!(step(&rects, held(0), 0, Arrow::Down), Some(3));
    assert_eq!(step(&rects, held(4), 4, Arrow::Up), Some(1));
    assert_eq!(step(&rects, held(4), 4, Arrow::Down), None);
}

#[test]
fn an_arrow_stops_at_the_edge_and_does_not_wrap_to_the_next_row() {
    let rects = six();
    assert_eq!(step(&rects, rects[2], 2, Arrow::Right), None);
    assert_eq!(step(&rects, rects[3], 3, Arrow::Left), None);
    assert_eq!(step(&rects, rects[0], 0, Arrow::Up), None);
}

#[test]
fn a_card_in_the_next_row_nearest_in_the_row_is_taken() {
    // Down from the right end of a short row lands under it, and from the
    // middle of the first row lands under the middle.
    let mut rects = six();
    rects.truncate(5);
    assert_eq!(step(&rects, rects[2], 2, Arrow::Down), Some(4));
    assert_eq!(step(&rects, rects[1], 1, Arrow::Down), Some(4));
}
