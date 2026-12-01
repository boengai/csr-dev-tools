//! [`TextareaField`], `main`'s `FieldForm` with a `textarea` input: a field
//! under its label that takes the height of the pane it sits in.

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;

/// What tells the fields' ids apart, as React's `useId` does.
static NEXT_ID: AtomicU32 = AtomicU32::new(0);

/// A [`TextField`](super::text_field::TextField) of several lines. `main`'s
/// `TextAreaInput` takes the pane's height, from four rows up to `90dvh`, and
/// scrolls past it: hence `h-auto` and no `items-center`.
#[component]
pub(crate) fn TextareaField(
    label: String,
    /// The textarea's `name`, which the specs find it by.
    name: &'static str,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
) -> Element {
    let id = use_hook(|| format!("field-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    rsx! {
        fieldset { class: "flex min-h-0 w-full grow flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: "{id}",
                id: "{id}-label",
                "{label}"
            }
            div { class: "flex h-auto max-h-[90dvh] min-h-0 w-full grow cursor-pointer flex-col gap-2 rounded-sm border border-gray-700 bg-gray-950 px-4 py-2 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]",
                textarea {
                    class: "w-full grow resize-none",
                    id: "{id}",
                    name,
                    rows: 4,
                    autocomplete: "off",
                    autocorrect: "off",
                    spellcheck: "false",
                    placeholder,
                    value,
                    oninput: move |event| on_input.call(event.value()),
                }
            }
        }
    }
}
