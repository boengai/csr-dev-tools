//! The `list` output, `main`'s `ListOutput` in `GeneratorOutput.tsx`: one
//! value to a row, a Copy for the row and a Copy for all of them in the label.

use dioxus::prelude::*;

use super::props::ListOutput;
use crate::components::copy_button::CopyButton;

/// The output region (`data-slot="tool-output"`): its label with the number of
/// rows and a Copy for all of them, then the rows each with a Copy of its own,
/// or the placeholder while there are none. The rows are numbered when there
/// is more than one.
pub(super) fn list_output(output: ListOutput, values: &[String]) -> Element {
    let ListOutput {
        label,
        item_label,
        placeholder,
    } = output;
    let count = values.len();
    let numbered = count > 1;
    rsx! {
        div {
            class: "flex min-h-0 w-full grow flex-col",
            "data-has-value": (count > 0).then_some(""),
            "data-output-kind": "list",
            "data-slot": "tool-output",
            section { class: "flex min-h-0 w-full grow flex-col gap-1",
                div { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                    span {
                        if count > 0 {
                            "{label} ({count})"
                        } else {
                            "{label}"
                        }
                    }
                    CopyButton {
                        label: format!("all {label}"),
                        value: values.join("\n"),
                    }
                }
                div { class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                    if count > 0 {
                        ol { class: "flex flex-col gap-1",
                            for (place, value) in values.iter().enumerate() {
                                // A list can repeat a value, so the place is in the key.
                                li {
                                    key: "{place}-{value}",
                                    class: "flex items-center justify-between gap-2",
                                    span {
                                        if numbered {
                                            span { class: "text-gray-600", "{place + 1}. " }
                                        }
                                        "{value}"
                                    }
                                    CopyButton {
                                        label: format!("{item_label} {}", place + 1),
                                        value: value.clone(),
                                    }
                                }
                            }
                        }
                    } else {
                        span { class: "text-gray-600", "{placeholder}" }
                    }
                }
            }
        }
    }
}
