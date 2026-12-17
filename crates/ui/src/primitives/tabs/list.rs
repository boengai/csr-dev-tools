//! The tablist and its tabs.

use dioxus::events::MountedEvent;
use dioxus::prelude::*;

use super::event::key_of;
use super::keys;
use super::state::{Handles, use_handles};

/// What the list needs to draw one tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TabLabel {
    pub(super) value: String,
    pub(super) id: String,
    pub(super) controls: String,
    pub(super) text: String,
    pub(super) disabled: bool,
}

#[component]
pub(super) fn TabList(
    labels: Vec<TabLabel>,
    selected: Option<usize>,
    aria_label: Option<String>,
    on_pick: EventHandler<usize>,
) -> Element {
    let handles = use_handles();
    use_context_provider(|| handles);
    // The tab that has focus, by value: the arrow keys start from it, and it is the tab stop.
    let focused = use_signal(|| None::<String>);
    let enabled: Vec<bool> = labels.iter().map(|label| !label.disabled).collect();
    let values: Vec<String> = labels.iter().map(|label| label.value.clone()).collect();
    let at_focus = focused
        .read()
        .as_deref()
        .and_then(|value| values.iter().position(|v| v == value));
    let stop = keys::tab_stop(&enabled, selected, at_focus);
    rsx! {
        div {
            role: "tablist",
            "aria-orientation": "horizontal",
            aria_label,
            class: "mb-2 flex w-full flex-row before:h-0.5 before:w-1 before:self-end before:bg-primary/30 after:h-0.5 after:grow after:self-end after:bg-primary/30",
            onkeydown: move |event| {
                let Some(key) = key_of(&event) else {
                    return;
                };
                // The signal, not the last render's stop: focus may have moved since.
                let at = focused
                    .peek()
                    .as_deref()
                    .and_then(|value| values.iter().position(|v| v == value));
                let Some(from) = at.or(stop) else {
                    return;
                };
                if let Some(to) = keys::target(key, &enabled, from) {
                    event.prevent_default();
                    on_pick.call(to);
                    if let Some(value) = values.get(to) {
                        handles.focus(value);
                    }
                }
            },
            for (index, label) in labels.into_iter().enumerate() {
                Tab {
                    key: "{label.value}",
                    index,
                    label,
                    selected: selected == Some(index),
                    stop: stop == Some(index),
                    focused,
                    on_pick,
                }
            }
        }
    }
}

/// One tab: a button that selects its panel. It is a tab stop only while it is
/// the selected one, and the arrow keys move between tabs (roving `tabindex`).
#[component]
fn Tab(
    index: usize,
    label: TabLabel,
    selected: bool,
    stop: bool,
    focused: Signal<Option<String>>,
    on_pick: EventHandler<usize>,
) -> Element {
    let handles = use_context::<Handles>();
    let mut focused = focused;
    let (mounted, focus, gone, clicked) = (
        label.value.clone(),
        label.value.clone(),
        label.value.clone(),
        label.value.clone(),
    );
    // A tab that goes without a blur must not leave itself the one that has focus.
    use_drop(move || {
        handles.forget(&gone);
        // The list may be going too, and its signal with it.
        if let Ok(mut at_focus) = focused.try_write()
            && at_focus.as_deref() == Some(gone.as_str())
        {
            *at_focus = None;
        }
    });
    rsx! {
        button {
            id: label.id,
            r#type: "button",
            role: "tab",
            class: "relative shrink-0 cursor-pointer rounded-t-md px-5 py-2 text-gray-400 transition-colors before:pointer-events-none before:absolute before:inset-x-1 before:inset-y-0 before:rounded-t-md before:border before:border-b-0 before:border-primary/30 before:opacity-0 after:absolute after:inset-x-0 after:bottom-0 after:h-0.5 after:bg-primary/30 hover:bg-primary/10 focus-visible:ring-2 focus-visible:ring-primary disabled:pointer-events-none disabled:opacity-50 aria-selected:pointer-events-none aria-selected:text-white aria-selected:before:opacity-100 aria-selected:after:hidden",
            tabindex: if stop { "0" } else { "-1" },
            "aria-selected": "{selected}",
            "aria-controls": label.controls,
            disabled: label.disabled,
            onmounted: move |event: MountedEvent| handles.remember(&mounted, event.data()),
            onfocus: move |_| focused.set(Some(focus.clone())),
            onblur: move |_| focused.set(None),
            // Safari does not focus a button it is clicked on, and the arrow keys need focus here.
            onclick: move |_| {
                on_pick.call(index);
                handles.focus(&clicked);
            },
            "{label.text}"
        }
    }
}
