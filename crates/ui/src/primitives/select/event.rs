//! The select's key for a keyboard event.

use dioxus::prelude::*;

use super::keys::Key as SelectKey;

/// The select's key for a keyboard event, or `None` for one it leaves to the
/// browser: any with Ctrl, Alt or Meta held, and any that is not a key it
/// answers.
pub(super) fn key_of(event: &KeyboardEvent) -> Option<SelectKey> {
    let held = event.modifiers();
    if held.ctrl() || held.alt() || held.meta() {
        return None;
    }
    Some(match event.key() {
        Key::ArrowDown => SelectKey::ArrowDown,
        Key::ArrowUp => SelectKey::ArrowUp,
        Key::End => SelectKey::End,
        Key::Enter => SelectKey::Enter,
        Key::Escape => SelectKey::Escape,
        Key::Home => SelectKey::Home,
        Key::PageDown => SelectKey::PageDown,
        Key::PageUp => SelectKey::PageUp,
        Key::Tab => SelectKey::Tab,
        Key::Character(text) => {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(' '), None) => SelectKey::Space,
                (Some(letter), None) => SelectKey::Letter(letter),
                _ => return None,
            }
        }
        _ => return None,
    })
}
