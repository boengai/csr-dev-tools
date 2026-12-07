//! What a search finds, and what a key does to the highlight: `main`'s filter
//! and `useKeyboardListNav`, with no browser in them.

use dioxus::prelude::Key;

use super::PaletteItem;
use crate::text::trim_js;

/// The items `query` finds, in their order: all of them for a blank query,
/// and otherwise those whose name or category holds it.
pub(super) fn found<'a>(items: &'a [PaletteItem], query: &str) -> Vec<&'a PaletteItem> {
    let query = trim_js(query).to_ascii_lowercase();
    items
        .iter()
        .filter(|item| {
            [item.name, item.category]
                .iter()
                .any(|text| text.to_ascii_lowercase().contains(&query))
        })
        .collect()
}

/// Where `highlight` is among `len` items found: an owner can take items away
/// from under it, and it is then on the last one left.
pub(super) fn within(highlight: usize, len: usize) -> usize {
    highlight.min(len.saturating_sub(1))
}

/// What a key in the search field does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Keyed {
    /// The field's own key.
    Nothing,
    /// The palette takes the key and does nothing with it.
    Hold,
    Move(usize),
    /// Picks the highlighted item.
    Pick,
}

/// What `key` does with `highlight` among `len` items found. `repeated` is an
/// event of a key that is being held down.
pub(super) fn keyed(key: &Key, repeated: bool, highlight: usize, len: usize) -> Keyed {
    match key {
        Key::ArrowDown | Key::ArrowUp | Key::Enter if len == 0 => Keyed::Hold,
        Key::ArrowDown if highlight + 1 < len => Keyed::Move(highlight + 1),
        Key::ArrowDown => Keyed::Move(0),
        Key::ArrowUp => Keyed::Move(highlight.checked_sub(1).unwrap_or(len - 1)),
        Key::Enter if repeated => Keyed::Hold,
        Key::Enter => Keyed::Pick,
        _ => Keyed::Nothing,
    }
}
