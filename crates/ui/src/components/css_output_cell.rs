//! [`CssOutputCell`], `main`'s `CssOutputCell.tsx` in its default size: the
//! CSS a generator Tool has made, with a button that copies it.

use dioxus::prelude::*;

use crate::components::copy_button::CopyButton;

/// The CSS in `value`, under the label "CSS Output" and beside a copy button
/// named "Copy `copy_label` to clipboard". The text is shown as text, and a
/// change to it is announced politely.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::css_output_cell::CssOutputCell;
/// fn output() -> Element {
///     rsx! {
///         CssOutputCell {
///             copy_label: "CSS box-shadow",
///             value: "box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);",
///         }
///     }
/// }
/// ```
///
/// `main`'s `compact` size and `scrollable` option come with the first Tool
/// that needs them.
#[component]
pub fn CssOutputCell(copy_label: String, value: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2", "aria-live": "polite",
            div { class: "flex items-center gap-2",
                span { class: "text-body-sm font-medium text-gray-400", "CSS Output" }
                CopyButton { label: copy_label, value: value.clone() }
            }
            pre { class: "rounded-lg border border-gray-800 bg-gray-950 p-3 font-mono text-sm whitespace-pre-wrap text-gray-300",
                "{value}"
            }
        }
    }
}

#[cfg(test)]
mod tests;
