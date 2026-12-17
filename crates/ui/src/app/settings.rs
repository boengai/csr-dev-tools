//! The saved settings, app-wide as `main`'s `usePersistSettings` store is.
//!
//! The settings module reads and writes them. The main module asks only whether
//! the stars may be wanted, so the code that parses the saved value stays out
//! of it.

use dioxus::prelude::*;
use persist::{Saved, Store};
use registry::StorageKey;
use serde::{Deserialize, Serialize};

use crate::shells::local_store::LocalStore;

/// Zustand's version of the store.
const VERSION: u32 = 0;

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Values {
    show_background_animation: bool,
}

/// The store's `state`.
#[derive(Default, Serialize, Deserialize)]
struct State {
    value: Values,
}

struct Stored {
    saved: Saved<State>,
    state: State,
}

impl Stored {
    fn load(store: &dyn Store) -> Self {
        let (saved, state) = Saved::read_envelope(store, StorageKey::SETTINGS.as_str(), VERSION);
        Self { saved, state }
    }

    fn set_animation(&mut self, store: &dyn Store, on: bool) {
        self.state.value.show_background_animation = on;
        // A failed write is swallowed: the value in memory stays in use
        // (ADR-0032 decision 7).
        self.saved.write(store, &self.state).ok();
    }
}

/// Whether the saved text could turn the stars on. JSON spells that one way,
/// so a text without it never does, and its visitor downloads no settings.
fn could_animate(store: &dyn Store) -> bool {
    let saved = store.get(StorageKey::SETTINGS.as_str());
    saved.is_ok_and(|text| text.is_some_and(|text| text.contains("true")))
}

/// The app's settings, for the app's root to provide.
#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    /// `None` until the settings module first reads them.
    stored: Signal<Option<Stored>>,
    could_animate: bool,
}

impl Settings {
    pub fn unread() -> Self {
        Self {
            stored: Signal::new(None),
            could_animate: could_animate(&LocalStore),
        }
    }

    /// What the saved text could say until it is read, and the setting after.
    pub(super) fn may_animate(self) -> bool {
        let stored = self.stored.read();
        stored.as_ref().map_or(self.could_animate, |stored| {
            stored.state.value.show_background_animation
        })
    }

    pub(super) fn set_animation(mut self, on: bool) {
        if let Some(stored) = self.stored.write().as_mut() {
            stored.set_animation(&LocalStore, on);
        }
    }
}

/// The app's settings, read. After this, [`Settings::may_animate`] is the
/// setting itself.
pub(super) fn use_settings() -> Settings {
    let mut settings = use_context::<Settings>();
    use_hook(move || {
        if settings.stored.peek().is_none() {
            settings.stored.set(Some(Stored::load(&LocalStore)));
        }
    });
    settings
}

#[cfg(test)]
mod tests;
