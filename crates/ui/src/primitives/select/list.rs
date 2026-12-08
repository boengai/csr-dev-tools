//! The select's open list: a page-sized layer in the top layer, the listbox
//! on it, and a row for each option.

use dioxus::events::MountedEvent;
use dioxus::prelude::*;
use platform::ElementRef;

use super::SelectOption;
use super::state::State;
use crate::components::icons::CheckIcon;

/// A layer over the whole page: a press on it is a press outside the list, and
/// goes no further. The list sits on it.
///
/// It is in the select's own place in the tree, so a wheel in it would bubble
/// to the select's ancestors, and one that zooms on the wheel would take it
/// from the list. It stops here, as it never reaches them from `main`'s list,
/// which is under `<body>`.
#[component]
pub(super) fn Layer(
    list_id: String,
    aria_label: Option<String>,
    labelled_by: Option<String>,
) -> Element {
    let mut state = use_context::<State>();
    let data_side = state.popup.data_side();
    rsx! {
        div {
            popover: "manual",
            class: "fixed inset-0 m-0 h-full max-h-none w-full max-w-none overflow-visible border-0 bg-transparent p-0",
            onmounted: move |event: MountedEvent| {
                state.popup.layer.set(ElementRef::from_mounted(&event).ok());
            },
            onmousedown: move |_| state.close(),
            onwheel: move |event| event.stop_propagation(),
            onkeydown: move |event| state.on_key(&event),
            div {
                id: list_id,
                role: "listbox",
                tabindex: "-1",
                class: "popover fixed z-50 flex max-h-[30dvh] w-(--trigger-width) flex-col overflow-y-auto outline-none",
                class: "[transition:opacity_200ms_ease-out,scale_450ms_var(--ease-select-open),translate_450ms_var(--ease-select-open)] starting:translate-y-4 starting:scale-90 starting:opacity-0",
                aria_label,
                "aria-labelledby": labelled_by,
                "data-side": data_side,
                onmounted: move |event: MountedEvent| {
                    state.popup.list.set(ElementRef::from_mounted(&event).ok());
                },
                onmousedown: move |event| event.stop_propagation(),
                for (index, option) in state.options.read().iter().enumerate() {
                    OptionRow {
                        key: "{option.value}",
                        index,
                        option: option.clone(),
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn OptionRow(index: usize, option: SelectOption) -> Element {
    let state = use_context::<State>();
    let selected = (state.selected)() == Some(index);
    let disabled = option.disabled;
    rsx! {
        div {
            role: "option",
            tabindex: "-1",
            class: "flex shrink-0 cursor-pointer items-center justify-between truncate px-4 py-2 transition-colors hover:bg-primary/50 aria-disabled:cursor-not-allowed aria-disabled:opacity-50 aria-selected:pointer-events-none",
            "aria-selected": "{selected}",
            "aria-disabled": disabled.then_some("true"),
            "data-state": if selected { "checked" } else { "unchecked" },
            onmounted: move |event: MountedEvent| state.row_mounted(index, event.data()),
            // A press on a disabled option must not take focus from the highlighted one.
            onmousedown: move |event| {
                if disabled {
                    event.prevent_default();
                }
            },
            // A move, not an entry: the browser also reports an entry when a
            // list opens or scrolls under a still pointer, which would take
            // focus from the option the keys are on.
            onmousemove: move |_| {
                if !disabled {
                    state.hover(index);
                }
            },
            onclick: move |_| {
                if !disabled {
                    state.pick(index);
                    state.close();
                }
            },
            span { class: "whitespace-nowrap", "{option.label}" }
            if selected {
                span { class: "text-success",
                    CheckIcon { size: 20 }
                }
            }
        }
    }
}
