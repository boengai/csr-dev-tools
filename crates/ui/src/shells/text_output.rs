//! The `text` output block, `main`'s `CodeOutput`, which the Transformer and
//! the Codec shell draw alike.

use dioxus::prelude::*;

use crate::components::copy_button::CopyButton;

/// The output region of a `text` output: its label with a Copy that takes the
/// whole text, then the text in a block, or the placeholder while there is
/// none. The Copy is named "Copy `copy_label` to clipboard".
///
/// Drawing writes the text into the page and hands it to the Copy, so each
/// draw holds it twice over: the page takes a `String`, and so does
/// [`CopyButton`]. A shell draws on every keystroke, with the output of the
/// run before it.
pub(super) fn text_block(label: &str, copy_label: &str, placeholder: &str, text: &str) -> Element {
    rsx! {
        section {
            class: "flex min-h-0 w-full grow flex-col gap-1",
            "aria-label": "{label}",
            "data-has-value": (!text.is_empty()).then_some(""),
            "data-output-kind": "text",
            "data-slot": "tool-output",
            {code_block(label, copy_label, placeholder, text)}
        }
    }
}

/// A labelled block of text, `main`'s `CodeOutput` with a Copy in its label: a
/// `fieldset` of the label and the text, or the placeholder while there is
/// none. A `files` output draws one for each file.
pub(super) fn code_block(label: &str, copy_label: &str, placeholder: &str, text: &str) -> Element {
    let empty = text.is_empty();
    rsx! {
        fieldset { class: "flex min-h-0 w-full grow flex-col gap-1",
            // `pl-4`: on `main` the label sits inside a `label` that has
            // its own `pl-2`. That `label` has no field, so clicking it
            // pressed the Copy inside it: here it is a `div`.
            div { class: "flex min-h-8 shrink-0 items-center gap-1 pl-4 text-gray-400",
                span { "{label}" }
                // Disabled while the text is empty.
                CopyButton { label: copy_label.to_owned(), value: text.to_owned() }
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
