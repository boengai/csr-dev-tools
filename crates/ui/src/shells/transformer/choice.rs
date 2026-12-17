//! The choice control, `main`'s `renderControls` for a row of
//! `ToggleButton`s: one option pressed, and a press runs the Tool at once.
//!
//! A Tool's module holds the control only if the Tool has a choice: the shell
//! reaches it through the Tool's [`Controls`], as it does a source and an
//! output.

use dioxus::prelude::*;

use super::controls::Controls;
use super::run::Transform;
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
    /// the name of its Copy. A Tool with a pair of choices has each name its
    /// part ("HMAC-SHA-256", then "(hex)"), and the output is the two parts
    /// with a space between.
    pub result_label: fn(&str) -> String,
}

/// A Tool with one choice, which names its output.
pub(super) struct Single(pub(super) Choice);

impl Controls for Single {
    fn initial(&self) -> String {
        self.0.initial.to_owned()
    }

    fn label(&self, chosen: &str) -> String {
        (self.0.result_label)(chosen)
    }

    fn draw(&self, transform: Transform) -> Element {
        choice_controls(&self.0, &transform.choice(), move |option| {
            let mut transform = transform;
            transform.choose(option);
        })
    }
}

/// The row above the status slot: a button for each option, the one chosen
/// pressed.
pub(super) fn choice_controls<F: Fn(String) + Clone + 'static>(
    choice: &Choice,
    chosen: &str,
    on_choose: F,
) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-end gap-4", {choice_row(choice, chosen, on_choose)} }
    }
}

/// The buttons of one choice. `on_choose` takes the option a press names.
pub(super) fn choice_row<F: Fn(String) + Clone + 'static>(
    choice: &Choice,
    chosen: &str,
    on_choose: F,
) -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for option in choice.options.iter().copied() {
                ToggleButton {
                    key: "{option}",
                    aria_label: format!("Select {option} {}", choice.name),
                    pressed: option == chosen,
                    on_click: {
                        let on_choose = on_choose.clone();
                        move |()| on_choose(option.to_owned())
                    },
                    "{option}"
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
