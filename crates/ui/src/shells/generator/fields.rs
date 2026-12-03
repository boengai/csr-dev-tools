//! The `fields` output, `main`'s `FieldsOutput` in `GeneratorOutput.tsx`:
//! label/value rows, each with a Copy unless its row has none.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::field_list::{Field, FieldList};

/// The output region (`data-slot="tool-output"`), named by `label` for the
/// reader of the page and with no label drawn: the rows, or the placeholder in
/// a box while there are none.
pub(super) fn fields_output(label: &str, placeholder: &str, fields: &[Field]) -> Element {
    let empty = fields.is_empty();
    rsx! {
        div {
            class: "flex min-h-0 w-full grow flex-col",
            "data-has-value": (!empty).then_some(""),
            "data-output-kind": "fields",
            "data-slot": "tool-output",
            section {
                class: "flex min-h-0 w-full grow flex-col gap-1",
                "aria-label": "{label}",
                if empty {
                    div { class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                        span { class: "text-gray-600", "{placeholder}" }
                    }
                } else {
                    FieldList { fields: Rc::<[Field]>::from(fields) }
                }
            }
        }
    }
}
