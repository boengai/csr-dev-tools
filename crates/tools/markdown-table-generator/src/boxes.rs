//! The boxes the grid is made of, `main`'s `TextInput` in its compact size and
//! `FieldForm` with a `number` type: one for a cell, and a labelled one for the
//! number of rows or columns.

use dioxus::prelude::*;

/// What a box looks like, as `main`'s `inputVariants` write it, without its
/// padding and type size (the compact box and the labelled one set those).
const BOX: &str = "flex w-full grow cursor-pointer items-center justify-between gap-2 rounded-sm border border-gray-700 bg-gray-950 text-gray-200 transition-colors focus-within:border-primary focus-within:shadow-[0_0_0_2px_oklch(0.55_0.22_310/0.15)]";

/// A cell: a compact one-line box with no label drawn, named for the screen
/// reader and for the journeys by `label` and `name`.
#[component]
pub(crate) fn Cell(
    label: String,
    name: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "{BOX} px-2 py-1 text-body-xs",
            input {
                class: "w-full grow",
                aria_label: label,
                autocomplete: "off",
                autocorrect: "off",
                name,
                oninput: move |event| on_input.call(event.value()),
                placeholder,
                spellcheck: "false",
                r#type: "text",
                value,
            }
        }
    }
}

/// A labelled number box from `least` to `greatest`. A count is taken when the
/// box is committed (`change`: Enter, losing focus, or a step of an arrow key),
/// not on each key: `main` takes the first digit of `15` as a count of 1, which
/// is 2, and cuts the table down to it before the second digit arrives, so the
/// cells it cut are gone. A count it holds to the range (25 is 20) shows as the
/// range once it is taken, and the box is drawn again from the count when it
/// loses focus, whatever was typed (`05`); not on `change`, which an arrow key
/// fires at once, and the box would lose focus with it.
#[component]
pub(crate) fn NumberField(
    label: &'static str,
    name: &'static str,
    least: u32,
    greatest: u32,
    value: u32,
    on_change: EventHandler<String>,
) -> Element {
    let mut redrawn = use_signal(|| 0_u32);
    rsx! {
        fieldset { class: "flex w-full flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: name,
                "{label}"
            }
            div { class: "{BOX} px-4 py-2",
                // A list of one: Dioxus replaces an element when its key changes
                // only among siblings.
                for drawing in [redrawn()] {
                    input {
                        key: "{drawing}",
                        class: "w-full grow",
                        autocomplete: "off",
                        autocorrect: "off",
                        id: name,
                        max: "{greatest}",
                        min: "{least}",
                        name,
                        onblur: move |_| redrawn += 1,
                        onchange: move |event| on_change.call(event.value()),
                        spellcheck: "false",
                        r#type: "number",
                        value: "{value}",
                    }
                }
            }
        }
    }
}
