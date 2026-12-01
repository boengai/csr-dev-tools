//! The choice control, `main`'s `renderControls` for a row of
//! `ToggleButton`s: one option pressed, and a press runs the Tool at once.
//!
//! A Tool's module holds the control only if the Tool has a choice: the shell
//! reaches [`choice_controls`] through a function pointer, as it does a source
//! and an output.

use dioxus::prelude::*;

use crate::components::toggle_button::ToggleButton;

/// What a Tool chooses between.
#[derive(Clone, Copy)]
pub struct Choice {
    /// What the buttons choose, for their names: "algorithm" names the button
    /// of `MD5` "Select MD5 algorithm".
    pub name: &'static str,
    /// The values, each shown as its own label and handed to `compute`.
    pub options: &'static [&'static str],
    /// The option pressed when the Tool opens. It is one of `options`.
    pub initial: &'static str,
    /// Names the output for the option chosen ("SHA-256 Hash"), which is also
    /// the name of its Copy.
    pub result_label: fn(&str) -> String,
}

impl PartialEq for Choice {
    fn eq(&self, other: &Self) -> bool {
        (self.name, self.options, self.initial) == (other.name, other.options, other.initial)
            && std::ptr::fn_addr_eq(self.result_label, other.result_label)
    }
}

/// Draws the control: the choice, the option pressed, and what a press does.
pub(super) type DrawControls = fn(&Choice, &str, Callback<String>) -> Element;

/// The row above the status slot: a button for each option, the one chosen
/// pressed.
pub(super) fn choice_controls(
    choice: &Choice,
    chosen: &str,
    on_choose: Callback<String>,
) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-end gap-4",
            div { class: "flex flex-wrap gap-2",
                for option in choice.options.iter().copied() {
                    ToggleButton {
                        key: "{option}",
                        aria_label: format!("Select {option} {}", choice.name),
                        pressed: option == chosen,
                        on_click: move |()| on_choose.call(option.to_owned()),
                        "{option}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
