use dioxus::prelude::Key;

use crate::primitives::combobox::PaletteItem;
use crate::primitives::combobox::search::{Keyed, found, keyed};

pub(super) const ITEMS: [PaletteItem; 3] = [
    PaletteItem {
        id: "base64",
        emoji: "🔡",
        name: "Base64 Codec",
        category: "Encoding",
    },
    PaletteItem {
        id: "grid",
        emoji: "🔲",
        name: "Grid Generator",
        category: "CSS",
    },
    PaletteItem {
        id: "uuid",
        emoji: "🆔",
        name: "UUID Generator",
        category: "Generator",
    },
];

fn ids(query: &str) -> Vec<&'static str> {
    found(&ITEMS, query).iter().map(|item| item.id).collect()
}

#[test]
fn a_search_finds_by_name_or_category_ignoring_case_and_outer_space() {
    assert_eq!(ids("base"), ["base64"]);
    assert_eq!(ids("  BaSe64 "), ["base64"]);
    assert_eq!(ids("encoding"), ["base64"]);
    assert_eq!(ids("generator"), ["grid", "uuid"]);
    assert_eq!(ids("css"), ["grid"]);
    assert_eq!(ids("d g"), ["grid", "uuid"]);
    assert_eq!(ids("zzz"), Vec::<&str>::new());
}

/// Blank as JavaScript's `trim` reads it, which U+FEFF is part of.
#[test]
fn a_blank_search_finds_everything() {
    for query in ["", "   ", "\u{feff}\u{a0}"] {
        assert_eq!(ids(query), ["base64", "grid", "uuid"], "{query:?}");
    }
}

#[test]
fn the_arrows_wrap_and_enter_picks() {
    assert_eq!(keyed(&Key::ArrowDown, false, 0, 3), Keyed::Move(1));
    assert_eq!(keyed(&Key::ArrowDown, false, 2, 3), Keyed::Move(0));
    assert_eq!(keyed(&Key::ArrowUp, false, 2, 3), Keyed::Move(1));
    assert_eq!(keyed(&Key::ArrowUp, false, 0, 3), Keyed::Move(2));
    assert_eq!(keyed(&Key::ArrowDown, true, 0, 3), Keyed::Move(1));
    assert_eq!(keyed(&Key::Enter, false, 1, 3), Keyed::Pick);
    assert_eq!(keyed(&Key::Enter, true, 1, 3), Keyed::Hold);
}

#[test]
fn with_nothing_found_the_arrows_and_enter_do_nothing() {
    for key in [Key::ArrowDown, Key::ArrowUp, Key::Enter] {
        assert_eq!(keyed(&key, false, 0, 0), Keyed::Hold);
    }
    assert_eq!(keyed(&Key::Home, false, 0, 0), Keyed::Nothing);
}

/// The items changed under the highlight: no key may index past them.
#[test]
fn a_highlight_past_the_end_comes_back_round() {
    assert_eq!(keyed(&Key::ArrowDown, false, 7, 3), Keyed::Move(0));
    assert_eq!(
        keyed(&Key::ArrowDown, false, usize::MAX - 1, 3),
        Keyed::Move(0)
    );
}
