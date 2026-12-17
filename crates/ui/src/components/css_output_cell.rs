//! [`CssOutputCell`], `main`'s `CssOutputCell.tsx` in its default and compact
//! sizes: the CSS a generator Tool has made, with a button that copies it.

use dioxus::prelude::*;

use crate::components::copy_button::CopyButton;

/// The CSS in `value`, under the label "CSS Output" (or "CSS", when `size` is
/// [`CssOutputSize::Compact`]) and beside a copy button named "Copy
/// `copy_label` to clipboard". The text is shown as text, and a change to it
/// is announced politely.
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
/// With `scrollable`, the CSS sits in a box at most 16 rem (`max-h-64`) tall
/// that scrolls, for a Tool whose CSS can run long: `main`'s `scrollable`.
#[component]
pub fn CssOutputCell(
    copy_label: String,
    value: String,
    #[props(default)] size: CssOutputSize,
    #[props(default)] scrollable: bool,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2", "aria-live": "polite",
            div { class: "flex items-center gap-2",
                span { class: size.label_class(), "{size.label()}" }
                CopyButton { label: copy_label, value: value.clone() }
            }
            if scrollable {
                div { class: "max-h-64 overflow-auto",
                    pre { class: size.pre_class(), "{value}" }
                }
            } else {
                pre { class: size.pre_class(), "{value}" }
            }
        }
    }
}

/// How big the cell draws: `main`'s `size` variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CssOutputSize {
    /// The label "CSS Output" and the CSS in small text.
    #[default]
    Default,
    /// The label "CSS" and the CSS in extra-small text, for a Tool that shows
    /// the cell beside its controls.
    Compact,
}

impl CssOutputSize {
    fn label(self) -> &'static str {
        match self {
            Self::Default => "CSS Output",
            Self::Compact => "CSS",
        }
    }

    fn label_class(self) -> &'static str {
        match self {
            Self::Default => "text-body-sm font-medium text-gray-400",
            Self::Compact => "text-body-xs font-medium text-gray-400",
        }
    }

    fn pre_class(self) -> &'static str {
        match self {
            Self::Default => {
                "rounded-lg border border-gray-800 bg-gray-950 p-3 font-mono text-sm whitespace-pre-wrap text-gray-300"
            }
            Self::Compact => {
                "rounded-lg border border-gray-800 bg-gray-950 p-3 font-mono text-body-xs whitespace-pre-wrap text-gray-300"
            }
        }
    }
}

#[cfg(test)]
mod tests;
