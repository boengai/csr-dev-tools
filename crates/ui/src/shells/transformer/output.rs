//! The output side of the shell, `main`'s `TransformerOutputPane.tsx`, for
//! the `fields` kind.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::field_list::{Field, FieldList};

/// The output region (`data-slot="tool-output"`): its label, then the rows,
/// or the placeholder while there are none. Each row copies its own value.
#[component]
pub(super) fn FieldsOutput(label: String, placeholder: String, fields: Rc<[Field]>) -> Element {
    let empty = fields.is_empty();
    rsx! {
        section {
            class: "flex min-h-0 w-full grow flex-col gap-1",
            "aria-label": "{label}",
            "data-has-value": (!empty).then_some(""),
            "data-output-kind": "fields",
            "data-slot": "tool-output",
            span { class: "flex min-h-8 shrink-0 items-center gap-1 pl-2 text-gray-400",
                span { "{label}" }
            }
            if empty {
                div {
                    class: "flex min-h-24 grow items-center justify-center rounded-sm border border-gray-800 bg-gray-950 p-4 text-body-sm text-gray-600",
                    "data-slot": "output-placeholder",
                    "{placeholder}"
                }
            } else {
                FieldList { fields }
            }
        }
    }
}
