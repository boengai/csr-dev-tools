//! The select's button: what is picked, and a chevron.

use dioxus::events::MountedEvent;
use dioxus::prelude::*;
use platform::ElementRef;

use super::state::State;
use super::{SelectSize, SelectWidth};
use crate::components::icons::ChevronIcon;

#[component]
pub(super) fn Trigger(
    id: String,
    list_id: String,
    aria_label: Option<String>,
    labelled_by: Option<String>,
    placeholder: Option<String>,
    size: SelectSize,
    width: SelectWidth,
    disabled: bool,
    on_blur: Option<EventHandler<()>>,
) -> Element {
    let mut state = use_context::<State>();
    let open = (state.open)();
    let label = (state.selected)().and_then(|index| {
        state
            .options
            .read()
            .get(index)
            .map(|option| option.label.clone())
    });
    let placeholder_shown = label.is_none();
    let text = label.or(placeholder).unwrap_or_default();
    let width_class = width.class();
    let size_class = size.class();
    rsx! {
        button {
            id,
            r#type: "button",
            role: "combobox",
            class: "group flex cursor-pointer items-center justify-between gap-2 rounded-sm border border-gray-700 bg-gray-950 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)] disabled:cursor-not-allowed disabled:opacity-50 data-placeholder:text-gray-400 data-[state=open]:border-primary",
            class: "{width_class} {size_class}",
            aria_label,
            "aria-labelledby": labelled_by,
            "aria-haspopup": "listbox",
            "aria-autocomplete": "none",
            "aria-expanded": "{open}",
            "aria-controls": open.then_some(list_id),
            "data-state": if open { "open" } else { "closed" },
            "data-placeholder": placeholder_shown.then_some(""),
            disabled,
            onmounted: move |event: MountedEvent| {
                state.popup.trigger.set(ElementRef::from_mounted(&event).ok());
                state.trigger_mounted.set(Some(event.data()));
            },
            onclick: move |_| {
                if !(state.open)() {
                    state.open_on_pick();
                }
            },
            onkeydown: move |event| state.on_key(&event),
            onblur: move |_| {
                if let Some(report) = on_blur {
                    report.call(());
                }
            },
            span { class: "truncate", "{text}" }
            span { class: "text-gray-400 transition-transform duration-500 group-data-[state=open]:rotate-180",
                ChevronIcon { size: size.chevron() }
            }
        }
    }
}
