//! What the Tool draws, part by part, in the order `main` lays them out.

use dioxus::prelude::*;
use ui::components::copy_button::CopyButton;
use ui::components::text_field::TextField;
use ui::components::tool_status::ToolStatus;

use crate::form::Form;

/// The whole Tool for a form, in `main`'s order. What the visitor does is told
/// to the handlers, and the owner gives back a new form.
#[component]
pub(crate) fn Screen(
    form: Form,
    on_px: EventHandler<String>,
    on_rem: EventHandler<String>,
    on_base: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col items-center justify-center gap-4",
            ToolStatus { error: form.error().map(str::to_owned) }
            div {
                class: "flex w-full items-center *:w-1/2",
                "aria-live": "polite",
                TextField {
                    label: "PX",
                    name: "px",
                    placeholder: "16",
                    value: form.px().to_owned(),
                    on_input: move |value| on_px.call(value),
                    suffix: rsx! {
                        CopyButton { label: "PX", value: form.px().to_owned() }
                    },
                }
                TextField {
                    label: "REM",
                    name: "rem",
                    placeholder: "1",
                    value: form.rem().to_owned(),
                    on_input: move |value| on_rem.call(value),
                    suffix: rsx! {
                        CopyButton { label: "REM", value: form.rem().to_owned() }
                    },
                }
            }
            TextField {
                label: "Base (px)",
                name: "base",
                placeholder: "16",
                value: form.base().to_owned(),
                on_input: move |value| on_base.call(value),
            }
            if form.base_is_usable() {
                p { class: "text-center text-body-sm text-gray-400",
                    "Calculation based on a root font-size of {form.base()} pixel."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
