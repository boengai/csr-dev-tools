//! What a menu holds while it is on screen, and what a key, a pick or a close
//! does to it. Every field is a handle, so [`State`] is `Copy` and the trigger,
//! the list and the rows share it through context.

use std::rc::Rc;
use std::time::Duration;

use dioxus::events::MountedData;
use dioxus::prelude::*;
use platform::clock;

use super::MenuItem;
use super::keys::{self, OnMenu, OnTrigger};
use crate::primitives::list_keys::{ListKey, Typeahead, key_of};
use crate::primitives::popup::{Popup, use_popup};

#[derive(Clone, Copy)]
pub(super) struct State {
    pub(super) items: ReadSignal<Vec<MenuItem>>,
    pub(super) open: Signal<bool>,
    /// The item that has focus while the menu is open. `None` while focus is
    /// on the menu itself, as it is when a press opened it.
    pub(super) highlighted: Signal<Option<usize>>,
    typed: Signal<Typeahead>,
    pub(super) popup: Popup,
    pub(super) trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub(super) list_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub(super) row_mounted: CopyValue<Vec<Option<Rc<MountedData>>>>,
    /// The labels the menu opened with: its rows and highlight are positions
    /// in them.
    pub(super) opened_with: CopyValue<Vec<String>>,
}

pub(super) fn use_state(items: ReadSignal<Vec<MenuItem>>) -> State {
    State {
        items,
        open: use_signal(|| false),
        highlighted: use_signal(|| None),
        typed: use_signal(Typeahead::default),
        popup: use_popup(),
        trigger_mounted: use_hook(|| CopyValue::new(None)),
        list_mounted: use_hook(|| CopyValue::new(None)),
        row_mounted: use_hook(|| CopyValue::new(Vec::new())),
        opened_with: use_hook(|| CopyValue::new(Vec::new())),
    }
}

/// Puts focus on the element, as the browser's `focus()` does, which scrolls
/// it into view. The task outlives the component that asked: a pick closes the
/// menu, and its rows are gone before the task would run.
fn focus(target: Rc<MountedData>) {
    dioxus::core::spawn_forever(async move {
        drop(target.set_focus(true).await);
    });
}

pub(super) fn labels(items: &[MenuItem]) -> Vec<String> {
    items.iter().map(|item| item.label.clone()).collect()
}

impl State {
    /// Opens the menu with `at` highlighted: the first item for a key, none
    /// for a press, which leaves focus on the menu.
    pub(super) fn open_list(mut self, at: Option<usize>) {
        // The rows and the highlight are positions in these.
        self.opened_with.set(labels(&self.items.read()));
        // Each menu starts a search of its own, as Radix's does.
        self.typed.set(Typeahead::default());
        self.highlighted.set(at);
        self.open.set(true);
    }

    /// Closes the menu and puts focus back on the trigger.
    pub(super) fn close(mut self) {
        self.open.set(false);
        self.popup.take_down();
        self.list_mounted.set(None);
        self.highlighted.set(None);
        self.typed.set(Typeahead::default());
        self.row_mounted.write().clear();
        if let Some(target) = self.trigger_mounted.peek().clone() {
            focus(target);
        }
    }

    /// Calls the item's `on_select`, then closes the menu.
    pub(super) fn select(self, index: usize) {
        // Read and let go before calling out: `on_select` may write the items.
        // The row is a place in the items the menu opened with: an item that
        // has since taken that place is not the one that was shown.
        let picked = self
            .items
            .read()
            .get(index)
            .filter(|item| self.opened_with.peek().get(index) == Some(&item.label))
            .map(|item| item.on_select);
        if let Some(on_select) = picked {
            on_select.call(());
        }
        self.close();
    }

    /// A row has been drawn: keep its handle, to give it focus.
    pub(super) fn row_mounted(mut self, index: usize, data: Rc<MountedData>) {
        let mut mounted = self.row_mounted.write();
        if mounted.len() <= index {
            mounted.resize(index + 1, None);
        }
        mounted[index] = Some(data);
    }

    /// The pointer is over a row: it takes focus, as in Radix.
    pub(super) fn hover(mut self, index: usize) {
        if (self.highlighted)() != Some(index) {
            self.highlighted.set(Some(index));
        }
    }

    /// The pointer left a row: focus goes to the menu, as in Radix. Moving
    /// from one row to the next leaves one and enters the other, in that
    /// order, so the highlight ends on the second.
    pub(super) fn unhover(mut self, index: usize) {
        if (self.highlighted)() == Some(index) {
            self.highlighted.set(None);
        }
    }

    /// The menu itself has focus, as a press on its padding gives it: no row
    /// is the highlighted one.
    pub(super) fn menu_focused(mut self) {
        if (self.highlighted)().is_some() {
            self.highlighted.set(None);
        }
    }

    /// Focuses the highlighted row, or the menu when there is none, once the
    /// list is placed.
    pub(super) fn focus_highlighted(self) {
        if !(self.popup.shown)() {
            return;
        }
        let target = match (self.highlighted)() {
            Some(index) => self.row_mounted.peek().get(index).cloned().flatten(),
            None => self.list_mounted.peek().clone(),
        };
        if let Some(target) = target {
            focus(target);
        }
    }

    /// A key on the trigger or in the list.
    pub(super) fn on_key(self, event: &KeyboardEvent) {
        let Some(key) = key_of(event) else {
            return;
        };
        if (self.open)() {
            self.on_menu_key(key, event);
        } else {
            match keys::on_trigger(key, event.is_auto_repeating()) {
                OnTrigger::Ignore => {}
                OnTrigger::Hold => event.prevent_default(),
                OnTrigger::Open => {
                    event.prevent_default();
                    self.open_list((!self.items.read().is_empty()).then_some(0));
                }
            }
        }
    }

    fn on_menu_key(mut self, key: ListKey, event: &KeyboardEvent) {
        let now = clock::now().unwrap_or(Duration::ZERO);
        let shift = event.modifiers().shift();
        let outcome = keys::on_menu(
            key,
            shift,
            event.is_auto_repeating(),
            &self.items.read(),
            (self.highlighted)(),
            &mut self.typed.write(),
            now,
        );
        match outcome {
            OnMenu::Ignore => {}
            OnMenu::Hold => {
                event.prevent_default();
                // A dialog around the menu moves focus on Tab before this
                // runs: put it back, as the menu holds it.
                self.focus_highlighted();
            }
            OnMenu::Highlight(index) => {
                event.prevent_default();
                self.highlighted.set(Some(index));
            }
            OnMenu::Select(index) => {
                event.prevent_default();
                self.select(index);
            }
            OnMenu::Close => {
                // Escape is the menu's, so a dialog around it stays open.
                event.prevent_default();
                event.stop_propagation();
                self.close();
            }
        }
    }
}
