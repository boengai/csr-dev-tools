//! The cards and the grid around them.

use dioxus::prelude::*;

use super::super::{LoadingFile, PageCard, SortablePdfGrid, ThumbCard, ThumbFit};
use super::words;
use crate::primitives::sortable_grid::SortableItem;
use crate::test_support::templates::templates;
use crate::test_support::{attributes, text};

fn grid(children: Element, loading: Vec<LoadingFile>) -> Element {
    rsx! {
        SortablePdfGrid {
            items: vec![SortableItem::new("a", "a.pdf")],
            on_move: |_| {},
            loading,
            empty: rsx! {
                p { "Nothing added" }
            },
            {children}
        }
    }
}

fn page() -> Element {
    grid(
        rsx! {
            PageCard {
                id: "a",
                file_name: "a.pdf",
                page_index: 2,
                src: "blob:a",
                position: 7,
                on_remove: |()| {},
            }
        },
        vec![],
    )
}

#[test]
fn a_page_card_says_its_file_its_page_and_its_place() {
    let words = words(page);
    for expected in ["a.pdf", "p3", "#7"] {
        assert!(
            words.iter().any(|word| word == expected),
            "{expected} in {words:?}"
        );
    }
}

#[test]
fn a_page_card_names_its_picture_and_its_remove_badge_for_the_page() {
    let found = templates(page);
    for (name, value) in [
        ("alt", "a.pdf page 3"),
        ("aria-label", "Remove a.pdf page 3"),
    ] {
        assert!(
            found.set.contains(&(name, value.to_owned())),
            "{name} {value} in {:?} {:?}",
            found.set,
            found.attributes
        );
    }
}

#[test]
fn a_card_whose_item_is_not_turned_has_no_transform_and_a_turned_one_has() {
    fn idle() -> Element {
        grid(
            rsx! {
                ThumbCard {
                    id: "a",
                    alt: "a",
                    src: "blob:a",
                    remove_label: "Remove a",
                    on_remove: |()| {},
                }
            },
            vec![],
        )
    }
    fn turned() -> Element {
        grid(
            rsx! {
                ThumbCard {
                    id: "a",
                    alt: "a",
                    src: "blob:a",
                    remove_label: "Remove a",
                    on_remove: |()| {},
                    fit: ThumbFit::Cover,
                    rotation: 90,
                }
            },
            vec![],
        )
    }
    let absent = |value: Option<&dioxus::core::AttributeValue>| {
        matches!(value, None | Some(dioxus::core::AttributeValue::None))
    };
    assert!(absent(attributes(idle).get("transform")));
    assert_eq!(
        attributes(turned).get("transform"),
        Some(&text("rotate(90deg)"))
    );
    let covers = |app: fn() -> Element| {
        templates(app)
            .set
            .iter()
            .any(|(name, value)| *name == "class" && value.contains("object-cover"))
    };
    assert!(covers(turned));
    assert!(!covers(idle));
}

#[test]
fn a_file_being_read_has_a_card_that_says_so() {
    fn loading() -> Element {
        grid(rsx! {}, vec![LoadingFile::new(1, "big.pdf")])
    }
    let words = words(loading);
    assert!(words.iter().any(|word| word == "Loading…"), "{words:?}");
    assert!(words.iter().any(|word| word == "big.pdf"), "{words:?}");
}

#[test]
fn with_no_cards_and_no_file_being_read_the_grid_gives_way_to_the_empty_hint() {
    fn empty() -> Element {
        rsx! {
            SortablePdfGrid {
                items: vec![],
                on_move: |_| {},
                empty: rsx! {
                    p { "Nothing added" }
                },
            }
        }
    }
    let found = templates(empty);
    assert!(found.texts.contains(&"Nothing added"));
    assert!(!found.attributes.contains(&("role", "status")));
}

#[test]
fn a_grid_with_a_card_has_no_empty_hint_and_is_a_grid() {
    let found = templates(page);
    assert!(!found.texts.contains(&"Nothing added"));
    assert!(found.attributes.contains(&("role", "status")));
}

#[test]
fn a_file_being_read_is_a_grid_with_no_empty_hint() {
    fn loading() -> Element {
        rsx! {
            SortablePdfGrid {
                items: vec![],
                on_move: |_| {},
                loading: vec![LoadingFile::new(1, "a.pdf")],
                empty: rsx! {
                    p { "Nothing added" }
                },
            }
        }
    }
    let found = templates(loading);
    assert!(!found.texts.contains(&"Nothing added"));
    assert!(found.attributes.contains(&("role", "status")));
}
