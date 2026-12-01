//! A key field and a pair of choices, `main`'s `renderControls` for HMAC
//! Generator: a one-line field for the secret key, then two rows of
//! `ToggleButton`s (the algorithm, the encoding), all on one row above the
//! status slot. A press runs the Tool at once; the key is debounced like the
//! source, as `main`'s `setFields` is.
//!
//! The pair is held as one `String`, its two options joined by [`JOIN`], so no
//! new `Signal` or `Callback` type reaches a Tool's module (the choice control
//! is held the same way).

use dioxus::prelude::*;

use super::choice::{Choice, choice_row};
use super::controls::Controls;
use super::run::Transform;
use crate::components::text_field::TextField;

/// A second required input, drawn in the controls row.
#[derive(Clone, Copy, PartialEq)]
pub struct KeyField {
    pub label: &'static str,
    /// The input's `name`, which the specs find it by.
    pub name: &'static str,
    pub placeholder: &'static str,
}

/// Joins the two options held as one choice. No option holds it.
const JOIN: char = '\u{1f}';

/// The two options held as one choice.
pub(super) fn pair(chosen: &str) -> [&str; 2] {
    let (first, second) = chosen.split_once(JOIN).unwrap_or((chosen, ""));
    [first, second]
}

/// The two options as one choice.
fn join(first: &str, second: &str) -> String {
    format!("{first}{JOIN}{second}")
}

/// A Tool with a key, and two choices that each name a part of its output.
pub(super) struct Keyed {
    pub(super) key: KeyField,
    pub(super) choices: [Choice; 2],
}

impl Controls for Keyed {
    fn initial(&self) -> String {
        let [first, second] = &self.choices;
        join(first.initial, second.initial)
    }

    fn label(&self, chosen: &str) -> String {
        let [first, second] = &self.choices;
        let [chosen_first, chosen_second] = pair(chosen);
        format!(
            "{} {}",
            (first.result_label)(chosen_first),
            (second.result_label)(chosen_second)
        )
    }

    fn draw(&self, transform: Transform) -> Element {
        let [first, second] = &self.choices;
        let chosen = transform.choice();
        let [chosen_first, chosen_second] = pair(&chosen);
        let (kept_first, kept_second) = (chosen_first.to_owned(), chosen_second.to_owned());
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                div { class: "w-full sm:w-64",
                    TextField {
                        label: self.key.label,
                        name: self.key.name,
                        placeholder: self.key.placeholder,
                        value: transform.key(),
                        on_input: move |key| {
                            let mut transform = transform;
                            transform.key_input(key);
                        },
                    }
                }
                {
                    choice_row(
                        first,
                        chosen_first,
                        move |option| {
                            let mut transform = transform;
                            transform.choose(join(&option, &kept_second));
                        },
                    )
                }
                {
                    choice_row(
                        second,
                        chosen_second,
                        move |option| {
                            let mut transform = transform;
                            transform.choose(join(&kept_first, &option));
                        },
                    )
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
