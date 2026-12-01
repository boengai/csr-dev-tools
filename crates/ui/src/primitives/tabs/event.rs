//! The tabs' key for a keyboard event.

use dioxus::prelude::*;

use super::keys::Key as TabKey;

/// The tabs' key for a keyboard event, or `None` for one they leave to the
/// browser: any with a modifier held (Radix ignores Shift too), and any that is
/// not a key they answer.
pub(super) fn key_of(event: &KeyboardEvent) -> Option<TabKey> {
    let held = event.modifiers();
    if held.ctrl() || held.alt() || held.meta() || held.shift() {
        return None;
    }
    match event.key() {
        Key::ArrowLeft => Some(TabKey::ArrowLeft),
        Key::ArrowRight => Some(TabKey::ArrowRight),
        Key::End => Some(TabKey::End),
        Key::Home => Some(TabKey::Home),
        _ => None,
    }
}
