//! The handles to the tabs on screen, which a key needs to move focus.

use std::collections::HashMap;
use std::rc::Rc;

use dioxus::events::MountedData;
use dioxus::prelude::*;

/// The drawn tabs, by value, so a tab that changes position keeps its handle.
/// `Copy`, so each tab holds it through context.
#[derive(Clone, Copy)]
pub(super) struct Handles(CopyValue<HashMap<String, Rc<MountedData>>>);

pub(super) fn use_handles() -> Handles {
    Handles(use_hook(|| CopyValue::new(HashMap::new())))
}

impl Handles {
    /// A tab has been drawn: keep its handle, to give it focus.
    pub(super) fn remember(mut self, value: &str, data: Rc<MountedData>) {
        self.0.write().insert(value.to_owned(), data);
    }

    /// Puts focus on a tab, as the browser's `focus()` does.
    pub(super) fn focus(self, value: &str) {
        let Some(target) = self.0.peek().get(value).cloned() else {
            return;
        };
        spawn(async move {
            drop(target.set_focus(true).await);
        });
    }
}
