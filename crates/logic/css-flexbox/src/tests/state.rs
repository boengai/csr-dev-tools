//! What the container starts with, and what the gap box does.

use super::*;

#[test]
fn the_default_container_has_the_expected_default_values() {
    let flexbox = Flexbox::default();
    assert_eq!(flexbox.align_items.value(), "stretch");
    assert_eq!(flexbox.direction.value(), "row");
    assert_eq!(flexbox.gap_text(), "8");
    assert_eq!(flexbox.justify_content.value(), "flex-start");
    assert_eq!(flexbox.wrap.value(), "nowrap");
}

#[test]
fn the_default_item_has_the_expected_default_values() {
    let item = Item::default();
    assert_eq!(item.get(Field::Grow), 0.0);
    assert_eq!(item.get(Field::Shrink), 1.0);
    assert_eq!(item.get(Field::Order), 0.0);
}

#[test]
fn it_starts_with_three_items_and_none_selected() {
    let flexbox = Flexbox::default();
    assert_eq!(flexbox.items().len(), 3);
    assert_eq!(flexbox.selected(), None);
}

#[test]
fn an_empty_box_is_zero() {
    assert_eq!(gap("").gap_text(), "0");
}

#[test]
fn a_lone_minus_changes_nothing() {
    assert_eq!(gap("-").gap_text(), "8");
    assert_eq!(gap("abc").gap_text(), "8");
}

#[test]
fn a_negative_gap_is_kept_but_copied_as_zero() {
    let flexbox = gap("-5");
    assert_eq!(flexbox.gap_text(), "-5");
    assert_eq!(flexbox.gap_css(), "-5px");
    assert!(flexbox.css().contains("gap: 0px;"));
}

#[test]
fn the_preview_gap_is_the_number_in_pixels() {
    assert_eq!(gap("12").gap_css(), "12px");
    assert_eq!(gap("1.5").gap_css(), "1.5px");
    assert_eq!(gap("1e21").gap_css(), "1e+21px");
}

#[test]
fn the_slider_runs_from_zero_to_64() {
    assert_eq!(GAP_RANGE, (0.0, 64.0));
}
