//! The menu's button: its label and a chevron, dressed as a small default
//! `Button`.

use dioxus::events::MountedEvent;
use dioxus::prelude::*;
use platform::ElementRef;

use super::state::State;
use crate::components::button::{ButtonSize, ButtonVariant, classes};
use crate::components::icons::ChevronIcon;

#[component]
pub(super) fn Trigger(
    id: String,
    list_id: String,
    label: String,
    test_id: Option<String>,
    disabled: bool,
) -> Element {
    let mut state = use_context::<State>();
    let open = (state.open)();
    rsx! {
        button {
            id,
            r#type: "button",
            class: "{classes(ButtonVariant::Default, ButtonSize::Small)}",
            // As on `Button`: without it WebKit leaves it out of the Tab order
            // and does not focus it on a click, so the menu could not hand
            // focus back to it.
            tabindex: "0",
            "aria-haspopup": "menu",
            "aria-expanded": "{open}",
            "aria-controls": open.then_some(list_id),
            "data-state": if open { "open" } else { "closed" },
            "data-disabled": disabled.then_some(""),
            "data-testid": test_id,
            disabled,
            onmounted: move |event: MountedEvent| {
                state.popup.trigger.set(ElementRef::from_mounted(&event).ok());
                state.trigger_mounted.set(Some(event.data()));
            },
            // A click opens it, as the select's does: a screen reader's click
            // and a tap open it too. A key never clicks it, because the key
            // handler keeps the browser from acting on Enter and Space.
            onclick: move |_| {
                if !(state.open)() {
                    state.open_list(None);
                }
            },
            onkeydown: move |event| state.on_key(&event),
            span { class: "flex items-center justify-center gap-x-2 [&>svg]:shrink-0",
                span { class: "inline-flex items-center gap-1",
                    "{label}"
                    ChevronIcon { size: 12 }
                }
            }
        }
    }
}
