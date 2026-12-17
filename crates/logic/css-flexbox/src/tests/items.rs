//! The buttons that add, remove and select items, and the numbers of one.

use super::*;

#[test]
fn the_plus_adds_an_item_up_to_ten() {
    let mut flexbox = Flexbox::default();
    for _ in 0..20 {
        flexbox.add_item();
    }
    assert_eq!(flexbox.items().len(), 10);
    assert_eq!(flexbox.items()[9], Item::default());
}

#[test]
fn the_minus_removes_the_last_item_down_to_three() {
    let mut flexbox = Flexbox::default();
    flexbox.add_item();
    flexbox.add_item();
    item(&mut flexbox, 4, Field::Order, "7");
    flexbox.remove_item();
    assert_eq!(flexbox.items().len(), 4);
    for _ in 0..20 {
        flexbox.remove_item();
    }
    assert_eq!(flexbox.items().len(), 3);
}

#[test]
fn a_removed_then_added_item_is_a_default_one() {
    let mut flexbox = Flexbox::default();
    flexbox.add_item();
    item(&mut flexbox, 3, Field::Grow, "5");
    flexbox.remove_item();
    flexbox.add_item();
    assert_eq!(flexbox.items()[3], Item::default());
}

#[test]
fn a_click_selects_an_item_and_a_second_click_deselects_it() {
    let mut flexbox = Flexbox::default();
    flexbox.toggle(1);
    assert_eq!(flexbox.selected(), Some((1, Item::default())));
    assert!(flexbox.is_selected(1));
    assert!(!flexbox.is_selected(0));
    flexbox.toggle(2);
    assert!(flexbox.is_selected(2));
    flexbox.toggle(2);
    assert_eq!(flexbox.selected(), None);
}

#[test]
fn a_click_on_no_item_selects_nothing() {
    let mut flexbox = Flexbox::default();
    flexbox.toggle(3);
    assert_eq!(flexbox.selected(), None);
    flexbox.toggle(0);
    flexbox.toggle(3);
    assert!(flexbox.is_selected(0));
}

#[test]
fn removing_the_selected_item_clears_the_selection() {
    let mut flexbox = Flexbox::default();
    flexbox.add_item();
    flexbox.toggle(3);
    flexbox.remove_item();
    assert_eq!(flexbox.selected(), None);
}

#[test]
fn removing_another_item_keeps_the_selection() {
    let mut flexbox = Flexbox::default();
    flexbox.add_item();
    flexbox.toggle(2);
    flexbox.remove_item();
    assert!(flexbox.is_selected(2));
}

#[test]
fn the_minus_at_three_items_keeps_the_selection() {
    let mut flexbox = Flexbox::default();
    flexbox.toggle(2);
    flexbox.remove_item();
    assert!(flexbox.is_selected(2));
}

#[test]
fn a_number_goes_to_its_item_and_field_only() {
    let mut flexbox = Flexbox::default();
    item(&mut flexbox, 1, Field::Grow, "3");
    item(&mut flexbox, 1, Field::Shrink, "0");
    item(&mut flexbox, 1, Field::Order, "-4");
    assert_eq!(flexbox.items()[0], Item::default());
    assert_eq!(flexbox.items()[2], Item::default());
    let item = flexbox.items()[1];
    assert_eq!(item.text(Field::Grow), "3");
    assert_eq!(item.text(Field::Shrink), "0");
    assert_eq!(item.text(Field::Order), "-4");
}

#[test]
fn an_empty_box_is_zero_and_text_that_is_not_a_number_changes_nothing() {
    let mut flexbox = Flexbox::default();
    item(&mut flexbox, 0, Field::Shrink, "");
    assert_eq!(flexbox.items()[0].text(Field::Shrink), "0");
    item(&mut flexbox, 0, Field::Shrink, "-");
    item(&mut flexbox, 0, Field::Shrink, "x");
    assert_eq!(flexbox.items()[0].text(Field::Shrink), "0");
}

#[test]
fn a_number_for_no_item_changes_nothing() {
    let mut flexbox = Flexbox::default();
    item(&mut flexbox, 3, Field::Grow, "2");
    assert_eq!(flexbox, Flexbox::default());
}

#[test]
fn the_sliders_run_as_main_runs_them() {
    assert_eq!(Field::Grow.range(), (0.0, 10.0));
    assert_eq!(Field::Shrink.range(), (0.0, 10.0));
    assert_eq!(Field::Order.range(), (-10.0, 10.0));
    let labels = Field::ALL.map(Field::label);
    assert_eq!(labels, ["flex-grow", "flex-shrink", "order"]);
}
