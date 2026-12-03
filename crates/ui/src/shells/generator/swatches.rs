//! The `swatches` output, `main`'s `SwatchesOutput` in `GeneratorOutput.tsx`: a
//! Copy all in the label, then one button per swatch, filled with its colour,
//! which copies its own value.

use dioxus::prelude::*;

use super::props::{Swatch, Swatches, SwatchesOutput};
use crate::components::copy_button::{CopyButton, copy_text};

/// The output region (`data-slot="tool-output"`): the label, then the swatches,
/// or the placeholder in a box while there are none.
pub(super) fn swatches_output(output: &SwatchesOutput, made: &Swatches) -> Element {
    let empty = made.swatches.is_empty();
    rsx! {
        div {
            class: "flex min-h-0 w-full grow flex-col",
            "data-has-value": (!empty).then_some(""),
            "data-output-kind": "swatches",
            "data-slot": "tool-output",
            section { class: "flex min-h-0 w-full grow flex-col gap-1",
                div { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                    span { "{output.label}" }
                    CopyButton {
                        label: output.copy_all_label.to_owned(),
                        value: made.copy_all.clone(),
                    }
                }
                if empty {
                    div { class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                        span { class: "text-gray-600", "{output.placeholder}" }
                    }
                } else {
                    ul { class: "grid grid-cols-1 gap-2 tablet:grid-cols-5",
                        // A palette can repeat a colour, so the place is part of the key.
                        for (index, swatch) in made.swatches.iter().enumerate() {
                            li { key: "{index}-{swatch.value}", class: "flex",
                                SwatchButton {
                                    item_label: output.item_label,
                                    swatch: swatch.clone(),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The swatch itself is the Copy, filled with its own colour. The colour is a
/// style property, set on the element, never text in a `style` string
/// (ADR-0034 §11): a colour that is not one is ignored by the browser.
#[component]
fn SwatchButton(item_label: &'static str, swatch: Swatch) -> Element {
    let Swatch {
        color,
        value,
        details,
    } = swatch;
    rsx! {
        button {
            class: "group relative flex min-h-24 w-full cursor-pointer flex-col items-center justify-end overflow-hidden rounded-lg border border-gray-700 p-2 transition-shadow hover:shadow-lg focus-visible:ring-2 focus-visible:ring-primary focus-visible:outline-none",
            r#type: "button",
            "aria-label": "Copy {item_label} {value} to clipboard",
            background_color: "{color}",
            onclick: move |_| copy_text(&value),
            span { class: "pointer-events-none absolute inset-0 bg-black/0 transition-colors group-hover:bg-black/40" }
            span { class: "relative z-10 flex flex-col items-center gap-0.5 text-center opacity-0 group-focus-within:opacity-100 group-hover:opacity-100",
                for (index, detail) in details.into_iter().enumerate() {
                    span {
                        key: "{index}",
                        class: "rounded bg-black/60 px-1.5 py-0.5 text-body-xs text-white",
                        "{detail}"
                    }
                }
            }
        }
    }
}
