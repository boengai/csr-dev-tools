//! A select and a row of toggles, and a note beside them, `main`'s
//! `renderControls` for Text Sort & Dedupe: Sort, then Dedupe, No Empty and
//! Trim, then "5 → 3 lines". A pick or a press runs the Tool at once.
//!
//! What the row holds is one `String`, the option and then a `1` or a `0` for
//! each toggle ([`Picked`]), so no new `Signal` or `Callback` type reaches a
//! Tool's module (the choice control is held the same way). A Tool that saves
//! its controls has them saved with its source ([`Stored`](super::Stored)).

use dioxus::prelude::*;

use super::controls::Controls;
use super::keyed::JOIN;
use super::run::Transform;
use crate::components::toggle_button::{ToggleButton, ToggleVariant};
use crate::primitives::select::{Select, SelectOption};
use crate::shells::codec::SelectChoice;

/// The select, `main`'s `FieldForm` with `type="select"`.
#[derive(Clone, Copy)]
pub struct OptionsSelect {
    /// Shown above the select, and what names it ("Sort").
    pub label: &'static str,
    /// The options, in the order the list shows them. `value` is what
    /// `compute` is handed.
    pub options: &'static [SelectChoice],
    /// The `value` picked when the Tool opens. It is one of `options`.
    pub initial: &'static str,
}

/// What an options row holds.
#[derive(Clone, Copy)]
pub struct Options {
    pub select: OptionsSelect,
    /// The labels of the toggles, each off when the Tool opens.
    pub toggles: &'static [&'static str],
    /// A note beside the toggles, from the source and the output it ran to.
    /// There is none while the output is empty.
    pub note: fn(&str, &str) -> String,
}

/// What the row has chosen, as a Tool's `compute` is handed it: the option
/// picked and which toggles are on.
#[derive(Clone, Copy)]
pub struct Picked<'a> {
    option: &'a str,
    on: &'a str,
}

impl<'a> Picked<'a> {
    /// What the string a `compute` is handed holds.
    pub fn of(chosen: &'a str) -> Self {
        let (option, on) = chosen.split_once(JOIN).unwrap_or((chosen, ""));
        Self { option, on }
    }

    /// The `value` of the option picked.
    pub fn option(self) -> &'a str {
        self.option
    }

    /// Whether the toggle at `index`, of the order `toggles` has, is on.
    pub fn is_on(self, index: usize) -> bool {
        self.on.as_bytes().get(index) == Some(&b'1')
    }

    /// The option and the toggles as one string: what a Tool that saves its
    /// controls turns its fields into.
    pub fn encode(option: &str, on: &[bool]) -> String {
        let on: String = on.iter().map(|&on| if on { '1' } else { '0' }).collect();
        format!("{option}{JOIN}{on}")
    }
}

/// The row with the label of the output it names.
pub(super) struct OptionsRow {
    pub(super) options: Options,
    pub(super) result_label: &'static str,
}

/// The id the select's label names it by: one Tool is open at a time.
const SELECT_ID: &str = "options-select";

impl Controls for OptionsRow {
    fn initial(&self) -> String {
        let off = vec![false; self.options.toggles.len()];
        Picked::encode(self.options.select.initial, &off)
    }

    fn label(&self, _: &str) -> String {
        self.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        let Options {
            select,
            toggles,
            note,
        } = self.options;
        let chosen = transform.choice();
        let picked = Picked::of(&chosen);
        let options = select
            .options
            .iter()
            .map(|choice| SelectOption::new(choice.value, choice.label))
            .collect::<Vec<_>>();
        let count = toggles.len();
        let note = transform.settled_output().and_then(|rows| {
            let output = &rows.first()?.value;
            (!output.is_empty()).then(|| note(&transform.source(), output))
        });
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                fieldset { class: "flex w-full flex-col gap-1",
                    label {
                        class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                        r#for: SELECT_ID,
                        id: "{SELECT_ID}-label",
                        "{select.label}"
                    }
                    Select {
                        id: SELECT_ID,
                        options,
                        value: Some(picked.option().to_owned()),
                        on_change: move |option: String| {
                            let mut transform = transform;
                            let chosen = transform.choice();
                            transform.choose(with_option(&chosen, &option, count));
                        },
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    for (index, label) in toggles.iter().copied().enumerate() {
                        ToggleButton {
                            key: "{label}",
                            pressed: picked.is_on(index),
                            variant: ToggleVariant::Subtle,
                            on_click: move |()| {
                                let mut transform = transform;
                                let chosen = transform.choice();
                                transform.choose(with_toggle(&chosen, index, count));
                            },
                            "{label}"
                        }
                    }
                }
                if let Some(note) = note {
                    span { class: "flex min-h-10 items-center text-body-xs text-gray-400",
                        "{note}"
                    }
                }
            }
        }
    }
}

/// The toggles of `chosen`, `count` of them.
pub(super) fn toggles_of(chosen: &str, count: usize) -> Vec<bool> {
    let picked = Picked::of(chosen);
    (0..count).map(|index| picked.is_on(index)).collect()
}

/// `chosen` with `option` picked. A press takes the toggles as they are when it
/// is made, not as they were when the row was drawn, so two presses before a
/// redraw both stand.
fn with_option(chosen: &str, option: &str, count: usize) -> String {
    Picked::encode(option, &toggles_of(chosen, count))
}

/// `chosen` with the toggle at `index` flipped.
fn with_toggle(chosen: &str, index: usize, count: usize) -> String {
    let mut on = toggles_of(chosen, count);
    if let Some(toggle) = on.get_mut(index) {
        *toggle = !*toggle;
    }
    Picked::encode(Picked::of(chosen).option(), &on)
}

#[cfg(test)]
mod tests;
