//! The output side of the shell, `main`'s `TransformerOutputPane.tsx`: one
//! function for each kind built so far, `fields` and `text`. The shell calls
//! one as a [`Draw`](super::Draw) and not as a component: it draws on every
//! change either way, and a component would add its props and its wrapper to
//! each Tool's module (each has a byte ceiling).

use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::field_list::{Field, FieldList};
use crate::shells::text_output::text_block;

/// The output region (`data-slot="tool-output"`): its label, then the rows,
/// or the placeholder while there are none. Each row copies its own value.
pub(super) fn fields_output(label: &str, placeholder: &str, fields: &Rc<[Field]>) -> Element {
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
                {placeholder_box(placeholder)}
            } else {
                FieldList { fields: Rc::clone(fields) }
            }
        }
    }
}

/// The empty state of an output that is not text: the Tool's placeholder in a
/// box (`data-slot="output-placeholder"`), where the output would be.
pub(super) fn placeholder_box(placeholder: &str) -> Element {
    rsx! {
        div {
            class: "flex min-h-24 grow items-center justify-center rounded-sm border border-gray-800 bg-gray-950 p-4 text-body-sm text-gray-600",
            "data-slot": "output-placeholder",
            "{placeholder}"
        }
    }
}

/// The text of a `text` output, which is the value of the one row the shell
/// keeps for it, exactly as `compute` returned it. It is what is shown and
/// what Copy takes.
pub(super) fn text_of(rows: &[Field]) -> &str {
    rows.first().map_or("", |row| row.value.as_str())
}

/// The output region of the `text` kind, `main`'s `CodeOutput` in its pane:
/// its label with a Copy named for the label, over the text of the one row.
pub(super) fn text_output(label: &str, placeholder: &str, rows: &Rc<[Field]>) -> Element {
    text_block(label, label, placeholder, text_of(rows))
}
