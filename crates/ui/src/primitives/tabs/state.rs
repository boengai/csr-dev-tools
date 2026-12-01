//! The handles to the tabs on screen, which a key needs to move focus.

use std::rc::Rc;

use dioxus::events::MountedData;
use dioxus::prelude::*;

/// The drawn tabs, by value, so a tab that changes position keeps its handle.
/// `Copy`, so each tab holds it through context.
#[derive(Clone, Copy)]
pub(super) struct Handles(CopyValue<Vec<(String, Rc<MountedData>)>>);

pub(super) fn use_handles() -> Handles {
    Handles(use_hook(|| CopyValue::new(Vec::new())))
}

impl Handles {
    /// A tab has been drawn: keep its handle, to give it focus.
    pub(super) fn remember(mut self, value: &str, data: Rc<MountedData>) {
        let mut handles = self.0.write();
        match handles.iter_mut().find(|(kept, _)| kept == value) {
            Some((_, handle)) => *handle = data,
            None => handles.push((value.to_owned(), data)),
        }
    }

    /// A tab has gone: drop its handle.
    ///
    /// A tab is dropped with the list that holds this, so it may find the list
    /// already gone.
    pub(super) fn forget(mut self, value: &str) {
        if let Ok(mut handles) = self.0.try_write() {
            handles.retain(|(kept, _)| kept != value);
        }
    }

    /// Puts focus on a tab, as the browser's `focus()` does.
    pub(super) fn focus(self, value: &str) {
        let Some(target) = (self.0.peek().iter())
            .find(|(kept, _)| kept == value)
            .map(|(_, handle)| handle.clone())
        else {
            return;
        };
        spawn(async move {
            drop(target.set_focus(true).await);
        });
    }
}
