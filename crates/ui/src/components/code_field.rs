//! [`CodeField`], `main`'s `FieldForm` with a `code` input: a field under its
//! label whose text is edited in `CodeMirror` (`main`'s `CodeInput`), through
//! the bridge (ADR-0033 §3).

mod editor;

use std::sync::atomic::Ordering;

use dioxus::prelude::*;

use self::editor::{editor_id, use_code_editor};
use super::text_field::NEXT_ID;

/// A [`TextareaField`](super::textarea_field::TextareaField) whose text is
/// edited in `CodeMirror`: line numbers, bracket matching, search. Like it, the
/// field takes the height of the pane it sits in and scrolls past `90dvh`.
///
/// `CodeMirror` loads the first time a field is drawn, so a page that draws
/// none downloads none of it. It is the plain bundle, with no language: the
/// code field of every shell highlights nothing.
///
/// A `custom` Tool draws it too, in its own layout. The label is drawn above the
/// field: a Tool whose editor has no label on `main` (an `aria-label` only) hides
/// it on the element around the field, which is where ADR-0034 §5 has a layout
/// tweak go, and the editor is still named by it.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::code_field::CodeField;
/// fn editor(sdl: String) -> Element {
///     rsx! {
///         CodeField {
///             label: "GraphQL SDL input",
///             name: "graphql-sdl-input",
///             placeholder: "Paste your schema here...",
///             value: sdl,
///             on_input: move |_| {},
///             on_fault: move |_| {},
///         }
///     }
/// }
/// ```
///
/// The editor is the box that holds `data-testid="code-input-{name}"`, where
/// `main`'s specs find it. Its textbox is named by the label, through
/// `aria-labelledby`, as `CodeMirror`'s `contenteditable` is no labelable
/// element.
///
/// `placeholder` is read when the editor opens, and `value` whenever it
/// changes: a `value` that is not what was typed replaces the text, and
/// `on_input` hears only what the user typed. A bridge that cannot load or
/// draw the editor is `on_fault`, for the Tool's status slot.
#[component]
pub fn CodeField(
    label: String,
    /// The `data-testid` suffix, which the specs find the editor by.
    name: &'static str,
    placeholder: String,
    value: String,
    on_input: EventHandler<String>,
    on_fault: EventHandler<String>,
) -> Element {
    let id = use_hook(|| format!("field-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    use_code_editor(&id, &placeholder, &value, on_input, on_fault);
    rsx! {
        fieldset { class: "flex min-h-0 w-full grow flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: "{id}",
                id: "{id}-label",
                "{label}"
            }
            div {
                class: "flex max-h-[90dvh] min-h-0 w-full grow flex-col overflow-scroll [&>div]:flex [&>div]:min-h-0 [&>div]:flex-1 [&>div]:flex-col [&_.cm-editor]:min-h-0 [&_.cm-editor]:flex-1",
                "data-testid": "code-input-{name}",
                // `CodeMirror` draws inside it, and Dioxus never gives it a child.
                div { id: editor_id(&id) }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
