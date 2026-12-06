//! What the grid and its cards draw: the roles, the names and the live region
//! that the browser's tools and a screen reader read.

use dioxus::core::AttributeValue;
use dioxus::prelude::*;

use super::super::{Move, SortableCard, SortableGrid, SortableHandle, SortableItem};
use crate::test_support::templates::templates;
use crate::test_support::{attributes, text};

fn items() -> Vec<SortableItem> {
    vec![
        SortableItem::new("a", "a.png"),
        SortableItem::new("b", "b.png"),
    ]
}

fn grid() -> Element {
    rsx! {
        SortableGrid { items: items(), on_move: |_| {},
            for item in items() {
                SortableCard {
                    key: "{item.id}",
                    id: "{item.id}",
                    on_remove: |()| {},
                    remove_label: "Remove {item.label}",
                    SortableHandle { "{item.label}" }
                }
            }
        }
    }
}

fn absent(value: Option<&AttributeValue>) -> bool {
    matches!(value, None | Some(AttributeValue::None))
}

#[test]
fn a_handle_is_a_focusable_button_that_says_it_is_sortable() {
    let found = templates(grid);
    for attribute in [
        ("role", "button"),
        ("tabindex", "0"),
        ("aria-roledescription", "sortable"),
        ("aria-disabled", "false"),
    ] {
        assert!(
            found.attributes.contains(&attribute),
            "{attribute:?} in {:?}",
            found.attributes
        );
    }
}

#[test]
fn an_idle_handle_is_not_pressed_and_an_idle_card_is_not_moved() {
    let set = attributes(grid);
    assert!(
        absent(set.get("aria-pressed")),
        "{:?}",
        set.get("aria-pressed")
    );
    assert!(absent(set.get("transform")), "{:?}", set.get("transform"));
}

#[test]
fn each_handle_is_described_by_the_one_instructions_element() {
    let found = templates(grid);
    let described: Vec<&str> = found
        .set
        .iter()
        .filter(|(name, _)| *name == "aria-describedby")
        .map(|(_, value)| value.as_str())
        .collect();
    let id: Vec<&str> = found
        .set
        .iter()
        .filter(|(name, _)| *name == "id")
        .map(|(_, value)| value.as_str())
        .collect();
    assert_eq!(described.len(), 2, "{:?}", found.set);
    assert_eq!(described[0], described[1]);
    assert!(id.contains(&described[0]), "{id:?} holds {}", described[0]);
}

#[test]
fn the_instructions_are_dnd_kits_words() {
    let found = templates(grid);
    let said = found
        .texts
        .iter()
        .chain(
            found
                .written
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .iter(),
        )
        .any(|text| text.starts_with("To pick up a draggable item, press the space bar."));
    assert!(said, "{:?} {:?}", found.texts, found.written);
}

#[test]
fn a_status_region_announces_assertively_and_whole() {
    let found = templates(grid);
    for attribute in [
        ("role", "status"),
        ("aria-live", "assertive"),
        ("aria-atomic", "true"),
    ] {
        assert!(found.attributes.contains(&attribute), "{attribute:?}");
    }
}

#[test]
fn a_card_has_a_remove_badge_named_by_the_owner_only_when_given_one() {
    fn bare() -> Element {
        rsx! {
            SortableGrid { items: items(), on_move: |_| {},
                SortableCard { id: "a",
                    SortableHandle { "a.png" }
                }
            }
        }
    }
    let with = attributes(grid);
    assert_eq!(with.get("aria-label"), Some(&text("Remove b.png")));
    let found = templates(bare);
    assert!(!found.tags.contains(&"button"), "{:?}", found.tags);
}

#[test]
fn a_move_puts_the_item_in_the_new_place_and_the_rest_keep_their_order() {
    let mut names = vec!["a", "b", "c", "d"];
    Move { from: 0, to: 2 }.apply(&mut names);
    assert_eq!(names, ["b", "c", "a", "d"]);
    Move { from: 3, to: 1 }.apply(&mut names);
    assert_eq!(names, ["b", "d", "c", "a"]);
    Move { from: 1, to: 1 }.apply(&mut names);
    assert_eq!(names, ["b", "d", "c", "a"]);
}

#[test]
fn a_move_outside_the_items_does_nothing() {
    let mut names = vec!["a", "b"];
    Move { from: 0, to: 2 }.apply(&mut names);
    Move { from: 5, to: 0 }.apply(&mut names);
    assert_eq!(names, ["a", "b"]);
}
