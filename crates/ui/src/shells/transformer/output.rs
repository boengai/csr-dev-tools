//! The output side of the shell, `main`'s `TransformerOutputPane.tsx`: one
//! function for each kind built so far, `fields` and `text`. The shell calls
//! one as a [`Draw`](super::Draw) and not as a component: it draws on every
//! change either way, and a component would add its props and its wrapper to
//! each Tool's module (each has a byte ceiling).

use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::copy_button::CopyButton;
use crate::components::field_list::{Field, FieldList};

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
                div {
                    class: "flex min-h-24 grow items-center justify-center rounded-sm border border-gray-800 bg-gray-950 p-4 text-body-sm text-gray-600",
                    "data-slot": "output-placeholder",
                    "{placeholder}"
                }
            } else {
                FieldList { fields: Rc::clone(fields) }
            }
        }
    }
}

/// The text of a `text` output, which is the value of the one row the shell
/// keeps for it, exactly as `compute` returned it. It is what is shown and
/// what Copy takes.
pub(super) fn text_of(rows: &[Field]) -> &str {
    rows.first().map_or("", |row| row.value.as_str())
}

/// The output region of the `text` kind, `main`'s `CodeOutput` in its pane: its
/// label with a Copy that takes the whole text, then the text in a block, or
/// the placeholder while there is none.
///
/// Drawing writes the text into the page and hands it to the Copy, so each
/// draw holds it twice over: the page takes a `String`, and so does
/// [`CopyButton`]. The shell draws on every keystroke, with the output of the
/// run before it.
pub(super) fn text_output(label: &str, placeholder: &str, rows: &Rc<[Field]>) -> Element {
    let text = text_of(rows);
    let empty = text.is_empty();
    rsx! {
        section {
            class: "flex min-h-0 w-full grow flex-col gap-1",
            "aria-label": "{label}",
            "data-has-value": (!empty).then_some(""),
            "data-output-kind": "text",
            "data-slot": "tool-output",
            fieldset { class: "flex min-h-0 w-full grow flex-col gap-1",
                // `pl-4`: on `main` the label sits inside a `label` that has
                // its own `pl-2`. That `label` has no field, so clicking it
                // pressed the Copy inside it: here it is a `div`.
                div { class: "flex min-h-8 shrink-0 items-center gap-1 pl-4 text-gray-400",
                    span { "{label}" }
                    // Disabled while the text is empty.
                    CopyButton { label: label.to_owned(), value: text.to_owned() }
                }
                pre {
                    class: "max-h-[90dvh] min-h-0 grow overflow-auto rounded-sm border border-gray-800 bg-gray-950 p-4 font-mono text-body-sm break-all whitespace-pre-wrap text-gray-200",
                    "data-has-value": (!empty).then_some(""),
                    if empty {
                        span { class: "text-gray-600", "{placeholder}" }
                    } else {
                        "{text}"
                    }
                }
            }
        }
    }
}
