//! The source fields of the transformer shell, each drawn through a function
//! pointer so a Tool's module holds only the one it names.

use dioxus::prelude::*;

use super::run::Transform;
use crate::components::code_field::CodeField;
use crate::components::text_field::TextField;
use crate::components::textarea_field::TextareaField;

/// Draws the source field: its label, a sample input, its text, what it does
/// with an edit, and the run it can fail, for a field that cannot work (a
/// bridge that did not load).
pub(super) type Source = fn(String, String, String, EventHandler<String>, &Transform) -> Element;

/// `main`'s `sourceKind: 'text'`: one line.
pub(super) fn text_source(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    _: &Transform,
) -> Element {
    rsx! {
        TextField {
            label,
            name: SOURCE_NAME,
            placeholder,
            value,
            on_input,
        }
    }
}

/// `main`'s `sourceKind: 'textarea'`: several lines.
pub(super) fn textarea_source(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    _: &Transform,
) -> Element {
    rsx! {
        TextareaField {
            label,
            name: SOURCE_NAME,
            placeholder,
            value,
            on_input,
        }
    }
}

/// `main`'s `sourceKind: 'code'`, its default: several lines in `CodeMirror`.
pub(super) fn code_source(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    transform: &Transform,
) -> Element {
    rsx! {
        CodeSource {
            label,
            placeholder,
            value,
            on_input,
            transform: *transform,
        }
    }
}

/// The code field, which has the run fail when its bridge does not load, so the
/// status slot says why. A component of its own for the handler that takes: no
/// other kind needs one, so the shell holds none.
#[component]
fn CodeSource(
    label: String,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    transform: Transform,
) -> Element {
    let mut transform = transform;
    let on_fault = use_callback(move |message: String| transform.fail(message));
    rsx! {
        CodeField {
            label,
            name: SOURCE_NAME,
            placeholder,
            value,
            on_input,
            on_fault,
        }
    }
}

/// The source field's `name`, which the specs find it by.
pub(super) const SOURCE_NAME: &str = "dialog-source";
