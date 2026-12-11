//! A card, and the sizes it says.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use ui::kits::sortable_pdf::SortablePdfGrid;
use ui::primitives::sortable_grid::SortableItem;

use super::classes::classes;
use crate::card::{ImageCard, file_size};

fn card() -> Element {
    rsx! {
        SortablePdfGrid {
            items: vec![SortableItem::new("image-0", "wide.png")],
            on_move: |_| {},
            ImageCard {
                id: "image-0",
                name: "wide.png",
                size: 1536,
                src: "blob:wide",
                rotation: 90,
                page: 2,
                on_remove: |()| {},
                on_rotate: |()| {},
            }
        }
    }
}

#[test]
fn a_card_names_its_image_its_page_and_its_size_and_can_turn_and_remove_it() {
    let mut dom = VirtualDom::new(card);
    let mut texts = Vec::new();
    let mut attributes = Vec::new();
    for edit in dom.rebuild_to_vec().edits {
        match edit {
            Mutation::CreateTextNode { value, .. } => texts.push(value),
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(value),
                ..
            } => attributes.push((name, value)),
            _ => {}
        }
    }
    for expected in ["wide.png", "Page 2", "1.5 KB"] {
        assert!(texts.iter().any(|shown| shown == expected), "{texts:?}");
    }
    for expected in [
        ("alt", "wide.png"),
        ("src", "blob:wide"),
        ("aria-label", "Rotate wide.png"),
        ("aria-label", "Remove wide.png"),
        ("title", "Rotation: 90°"),
        ("transform", "rotate(90deg)"),
    ] {
        assert!(
            attributes
                .iter()
                .any(|(name, value)| (*name, value.as_str()) == expected),
            "{expected:?} in {attributes:?}"
        );
    }
}

#[test]
fn the_rotate_button_shows_when_it_or_the_card_has_the_keyboard_focus() {
    let classes = classes(card);
    // The button is hidden until it is shown, and shown to the keyboard as it
    // is to the pointer (#880).
    let rotate = classes
        .iter()
        .find(|class| class.contains("-left-2"))
        .unwrap_or_else(|| panic!("no rotate button in {classes:?}"));
    for shown in [
        "opacity-0",
        "group-hover:opacity-100",
        "group-focus-within:opacity-100",
        "focus-visible:opacity-100",
    ] {
        assert!(
            rotate.split(' ').any(|class| class == shown),
            "{shown} in {rotate}"
        );
    }
}

#[test]
fn sizes_read_as_main_reads_them() {
    assert_eq!(file_size(0), "0 B");
    assert_eq!(file_size(1023), "1023 B");
    assert_eq!(file_size(1024), "1.0 KB");
    // 1.25 KB: `toFixed(1)` rounds the half up.
    assert_eq!(file_size(1280), "1.3 KB");
    assert_eq!(file_size(1536), "1.5 KB");
    assert_eq!(file_size(1024 * 1024 - 1), "1024.0 KB");
    assert_eq!(file_size(1024 * 1024), "1.0 MB");
    assert_eq!(file_size(5 * 1024 * 1024 + 512 * 1024), "5.5 MB");
}
