//! The keys that open and close the command palette, `main`'s `App.tsx`.

use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::events::{KeyDown, on_document_key_down};

/// ⌘K and Ctrl+K, wherever focus is. As on `main`, the key's value counts, so
/// Shift, which makes it `K`, does not.
pub(crate) fn opens_the_palette(key: &str, ctrl: bool, meta: bool) -> bool {
    (ctrl || meta) && key == "k"
}

fn pressed(key: &KeyDown) -> bool {
    opens_the_palette(key.key(), key.ctrl(), key.meta())
}

/// Calls `toggle` for each press, in place of what the browser does with it.
pub(crate) fn use_palette_keys(toggle: Callback<()>) {
    use_hook(move || {
        Rc::new(
            on_document_key_down(move |key| {
                if pressed(key) {
                    key.prevent_default();
                    toggle.call(());
                }
            })
            .inspect_err(|error| warn!("no search shortcut: {error}"))
            .ok(),
        )
    });
}

#[cfg(test)]
mod tests {
    use super::opens_the_palette;

    #[test]
    fn ctrl_or_meta_with_k_opens_it() {
        assert!(opens_the_palette("k", true, false));
        assert!(opens_the_palette("k", false, true));
        assert!(!opens_the_palette("k", false, false));
        assert!(!opens_the_palette("K", true, false));
        assert!(!opens_the_palette("j", true, true));
    }
}
