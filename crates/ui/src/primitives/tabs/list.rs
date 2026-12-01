//! The tablist and its tabs.

use dioxus::events::MountedEvent;
use dioxus::prelude::*;

use super::event::key_of;
use super::keys;
use super::state::{Handles, use_handles};

/// What the list needs to draw one tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TabLabel {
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
    let enabled: Vec<bool> = labels.iter().map(|label| !label.disabled).collect();
    let stop = keys::tab_stop(&enabled, selected);
    rsx! {
        div {
            role: "tablist",
            "aria-orientation": "horizontal",
            aria_label,
            class: "mb-2 flex w-full flex-row before:h-0.5 before:w-1 before:self-end before:bg-primary/30 after:h-0.5 after:grow after:self-end after:bg-primary/30",
            for (index, label) in labels.into_iter().enumerate() {
                Tab {
                    key: "{label.id}",
                    index,
                    label,
                    selected: selected == Some(index),
                    stop: stop == Some(index),
                    enabled: enabled.clone(),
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
    enabled: Vec<bool>,
    on_pick: EventHandler<usize>,
) -> Element {
    let handles = use_context::<Handles>();
    let disabled = label.disabled;
    rsx! {
        button {
            id: label.id,
            r#type: "button",
            role: "tab",
            class: "relative shrink-0 cursor-pointer rounded-t-md px-5 py-2 text-gray-400 transition-colors before:pointer-events-none before:absolute before:inset-x-1 before:inset-y-0 before:rounded-t-md before:border before:border-b-0 before:border-primary/30 before:opacity-0 after:absolute after:inset-x-0 after:bottom-0 after:h-0.5 after:bg-primary/30 hover:bg-primary/10 disabled:pointer-events-none disabled:opacity-50 aria-selected:pointer-events-none aria-selected:text-white aria-selected:before:opacity-100 aria-selected:after:hidden",
            tabindex: if stop { "0" } else { "-1" },
            "aria-selected": "{selected}",
            "aria-controls": label.controls,
            disabled,
            onmounted: move |event: MountedEvent| handles.remember(index, event.data()),
            onclick: move |_| on_pick.call(index),
            onkeydown: move |event| {
                let Some(key) = key_of(&event) else {
                    return;
                };
                if let Some(to) = keys::target(key, &enabled, index) {
                    event.prevent_default();
                    on_pick.call(to);
                    handles.focus(to);
                }
            },
            "{label.text}"
        }
    }
}
