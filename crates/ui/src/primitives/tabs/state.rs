//! The handles to the tabs on screen, which a key needs to move focus.

use std::rc::Rc;

use dioxus::events::MountedData;
use dioxus::prelude::*;

/// The drawn tabs, by position. `Copy`, so each tab holds it through context.
#[derive(Clone, Copy)]
pub(super) struct Handles(CopyValue<Vec<Option<Rc<MountedData>>>>);

pub(super) fn use_handles() -> Handles {
    Handles(use_hook(|| CopyValue::new(Vec::new())))
}

impl Handles {
    /// A tab has been drawn: keep its handle, to give it focus.
    pub(super) fn remember(mut self, index: usize, data: Rc<MountedData>) {
        let mut handles = self.0.write();
        if handles.len() <= index {
            handles.resize(index + 1, None);
        }
        handles[index] = Some(data);
    }

    /// Puts focus on a tab, as the browser's `focus()` does.
    pub(super) fn focus(self, index: usize) {
        let Some(Some(target)) = self.0.peek().get(index).cloned() else {
            return;
        };
        spawn(async move {
            drop(target.set_focus(true).await);
        });
    }
}
