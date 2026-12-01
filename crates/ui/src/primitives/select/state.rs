//! What a select holds while it is on screen, and what a key, a pick or a
//! close does to it. Every field is a handle, so [`State`] is `Copy` and the
//! trigger, the list and the rows share it through context.

use std::rc::Rc;
use std::time::Duration;

use dioxus::events::MountedData;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::clock;
use platform::popup::Side;

use super::SelectOption;
use super::event::key_of;
use super::keys::{self, Key, OnList, OnTrigger};
use super::typeahead::Typeahead;

#[derive(Clone, Copy)]
pub(super) struct State {
    pub(super) options: ReadSignal<Vec<SelectOption>>,
    pub(super) value: ReadSignal<Option<String>>,
    on_change: EventHandler<String>,
    /// The position of the picked option in `options`.
    pub(super) selected: Memo<Option<usize>>,
    pub(super) open: Signal<bool>,
    /// The option that has focus while the list is open.
    pub(super) highlighted: Signal<Option<usize>>,
    typed: Signal<Typeahead>,
    pub(super) trigger: Signal<Option<ElementRef>>,
    pub(super) layer: Signal<Option<ElementRef>>,
    pub(super) list: Signal<Option<ElementRef>>,
    pub(super) side: Signal<Side>,
    /// Set once the list is in the top layer and placed: only then can an
    /// option take focus.
    pub(super) shown: Signal<bool>,
    pub(super) trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub(super) option_mounted: CopyValue<Vec<Option<Rc<MountedData>>>>,
    /// The options the list opened with: its rows and highlight are
    /// positions in them.
    pub(super) opened_with: CopyValue<Vec<SelectOption>>,
}

pub(super) fn use_state(
    options: ReadSignal<Vec<SelectOption>>,
    value: ReadSignal<Option<String>>,
    on_change: EventHandler<String>,
) -> State {
    let selected = use_memo(move || {
        let value = value.read();
        let value = value.as_deref().filter(|value| !value.is_empty())?;
        options
            .read()
            .iter()
            .position(|option| option.value == value)
    });
    State {
        options,
        value,
        on_change,
        selected,
        open: use_signal(|| false),
        highlighted: use_signal(|| None),
        typed: use_signal(Typeahead::default),
        trigger: use_signal(|| None),
        layer: use_signal(|| None),
        list: use_signal(|| None),
        side: use_signal(|| Side::Bottom),
        shown: use_signal(|| false),
        trigger_mounted: use_hook(|| CopyValue::new(None)),
        option_mounted: use_hook(|| CopyValue::new(Vec::new())),
        opened_with: use_hook(|| CopyValue::new(Vec::new())),
    }
}

/// Puts focus on the element, as the browser's `focus()` does, which scrolls
/// it into view. The task outlives the component that asked: a pick closes the
/// list, and its rows are gone before the task would run.
fn focus(target: Rc<MountedData>) {
    dioxus::core::spawn_forever(async move {
        drop(target.set_focus(true).await);
    });
}

impl State {
    pub(super) fn open_list(mut self, at: Option<usize>) {
        // The rows and the highlight are positions in these options.
        self.opened_with.set(self.options.read().clone());
        // Each list starts a search of its own, as Radix's does.
        self.typed.set(Typeahead::default());
        self.highlighted.set(at);
        self.open.set(true);
    }

    /// Opens the list on the picked option, or the first that is not disabled.
    pub(super) fn open_on_pick(self) {
        let at = keys::opening_highlight(&self.options.read(), (self.selected)());
        self.open_list(at);
    }

    /// Closes the list and puts focus back on the trigger.
    pub(super) fn close(mut self) {
        self.open.set(false);
        self.shown.set(false);
        self.layer.set(None);
        self.list.set(None);
        self.highlighted.set(None);
        self.typed.set(Typeahead::default());
        self.option_mounted.write().clear();
        if let Some(target) = self.trigger_mounted.peek().clone() {
            focus(target);
        }
    }

    pub(super) fn pick(self, index: usize) {
        // Read and let go before calling out: `on_change` may write `options`.
        let picked = self
            .options
            .read()
            .get(index)
            .filter(|option| !option.disabled)
            .map(|option| option.value.clone());
        let Some(picked) = picked else {
            return;
        };
        if self.value.read().as_deref() != Some(picked.as_str()) {
            self.on_change.call(picked);
        }
    }

    /// A row has been drawn: keep its handle, to give it focus.
    pub(super) fn row_mounted(mut self, index: usize, data: Rc<MountedData>) {
        let mut mounted = self.option_mounted.write();
        if mounted.len() <= index {
            mounted.resize(index + 1, None);
        }
        mounted[index] = Some(data);
    }

    pub(super) fn hover(mut self, index: usize) {
        if (self.highlighted)() != Some(index) {
            self.highlighted.set(Some(index));
        }
    }

    /// Focuses the highlighted option, once the list is placed.
    pub(super) fn focus_highlighted(self) {
        if !(self.shown)() {
            return;
        }
        let Some(index) = (self.highlighted)() else {
            return;
        };
        if let Some(Some(target)) = self.option_mounted.peek().get(index).cloned() {
            focus(target);
        }
    }

    /// A key on the trigger or in the list.
    pub(super) fn on_key(self, event: &KeyboardEvent) {
        let Some(key) = key_of(event) else {
            return;
        };
        let now = clock::now().unwrap_or(Duration::ZERO);
        if (self.open)() {
            self.on_list_key(key, event, now);
        } else {
            self.on_trigger_key(key, event, now);
        }
    }

    fn on_trigger_key(mut self, key: Key, event: &KeyboardEvent, now: Duration) {
        let outcome = keys::on_trigger(
            key,
            &self.options.read(),
            (self.selected)(),
            &mut self.typed.write(),
            now,
        );
        match outcome {
            OnTrigger::Ignore => {}
            OnTrigger::Hold => event.prevent_default(),
            OnTrigger::Open(at) => {
                event.prevent_default();
                self.open_list(at);
            }
            OnTrigger::Pick(index) => {
                event.prevent_default();
                self.pick(index);
            }
        }
    }

    fn on_list_key(mut self, key: Key, event: &KeyboardEvent, now: Duration) {
        let outcome = match (self.highlighted)() {
            Some(at) => keys::on_list(key, &self.options.read(), at, &mut self.typed.write(), now),
            // Nothing to pick: only Escape and Tab mean anything.
            None if key == Key::Escape => OnList::Close,
            None if key == Key::Tab => OnList::Hold,
            None => OnList::Ignore,
        };
        match outcome {
            OnList::Ignore => {}
            OnList::Hold => event.prevent_default(),
            OnList::Highlight(index) => {
                event.prevent_default();
                self.highlighted.set(Some(index));
            }
            OnList::Pick(index) => {
                event.prevent_default();
                self.pick(index);
                self.close();
            }
            OnList::Close => {
                // Escape is the list's, so a dialog around it stays open.
                event.prevent_default();
                event.stop_propagation();
                self.close();
            }
        }
    }
}
