//! What the select and the dropdown menu share: the keys a list answers, and
//! typing to find one of its items.

mod typeahead;

use dioxus::prelude::*;

pub(in crate::primitives) use self::typeahead::{Candidate, Typeahead};

/// The keys a list answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::primitives) enum ListKey {
    ArrowDown,
    ArrowUp,
    End,
    Enter,
    Escape,
    Home,
    PageDown,
    PageUp,
    Space,
    Tab,
    /// A printable character: part of a search.
    Letter(char),
}

/// The list's key for a keyboard event, or `None` for one it leaves to the
/// browser: any with Ctrl, Alt or Meta held, and any that is not a key it
/// answers.
pub(in crate::primitives) fn key_of(event: &KeyboardEvent) -> Option<ListKey> {
    let held = event.modifiers();
    if held.ctrl() || held.alt() || held.meta() {
        return None;
    }
    Some(match event.key() {
        Key::ArrowDown => ListKey::ArrowDown,
        Key::ArrowUp => ListKey::ArrowUp,
        Key::End => ListKey::End,
        Key::Enter => ListKey::Enter,
        Key::Escape => ListKey::Escape,
        Key::Home => ListKey::Home,
        Key::PageDown => ListKey::PageDown,
        Key::PageUp => ListKey::PageUp,
        Key::Tab => ListKey::Tab,
        Key::Character(text) => {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(' '), None) => ListKey::Space,
                (Some(letter), None) => ListKey::Letter(letter),
                _ => return None,
            }
        }
        _ => return None,
    })
}
