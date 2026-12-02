//! What the Tool draws, in the order `main` lays it out.

use dioxus::prelude::*;
use logic_number_base::{Field, Fields};
use ui::components::copy_button::CopyButton;
use ui::components::text_field::TextField;
use ui::components::tool_status::ToolStatus;

/// The whole Tool for its boxes. What the visitor types is told to the
/// handler, and the owner gives back new boxes.
#[component]
pub(crate) fn Screen(fields: Fields, on_input: EventHandler<(Field, String)>) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            ToolStatus { error: fields.error().map(str::to_owned) }
            div {
                class: "flex w-full grow flex-col gap-4",
                "aria-live": "polite",
                for field in Field::ALL {
                    div {
                        key: "{field.name()}",
                        class: "flex min-h-0 flex-col gap-2",
                        TextField {
                            label: format!("{} (base {})", field.label(), field.base()),
                            name: field.name(),
                            placeholder: field.placeholder(),
                            value: fields.value(field).to_owned(),
                            on_input: move |text| on_input.call((field, text)),
                            label_extra: rsx! {
                                span { class: "ml-1 flex",
                                    CopyButton { label: field.label(), value: fields.value(field).to_owned() }
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
