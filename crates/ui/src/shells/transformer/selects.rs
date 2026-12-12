//! A row of selects, `main`'s `renderControls` with a `FieldForm` of
//! `type="select"` for each: CSS Formatter's Mode and Indent, SQL Formatter's
//! Dialect and Indent. A select can be shown only while another holds a value
//! (Indent while Mode is Beautify). A pick runs the Tool at once.
//!
//! What the row holds is one `String`, each select's value in order and
//! joined by [`JOIN`] ([`Picks`]), so no new `Signal` or `Callback` type
//! reaches a Tool's module (the options row is held the same way). A select
//! that is not shown keeps its value, as `main`'s `inputs` does.

use dioxus::prelude::*;

use registry::StorageKey;

use super::code_source;
use super::controls::Controls;
use super::keyed::JOIN;
use super::run::Transform;
use super::saved::{Stored, saved};
use super::tool::{Tool, TransformerSelectsShellProps};
use crate::entry::{ToolView, Transformer};
use crate::primitives::select::{Select, SelectOption};
use crate::shells::codec::SelectChoice;

/// One select of the row.
#[derive(Clone, Copy)]
pub struct RowSelect {
    /// Shown above the select, and what names it ("Indent").
    pub label: &'static str,
    /// The options, in the order the list shows them. `value` is what
    /// `compute` is handed.
    pub options: &'static [SelectChoice],
    /// The `value` picked when the Tool opens. It is one of `options`.
    pub initial: &'static str,
    /// The select shows only while the select at `.0` holds `.1`. `None`
    /// shows it always.
    pub only_while: Option<(usize, &'static str)>,
}

/// What a row of selects holds, and a note beside them.
#[derive(Clone, Copy)]
pub struct Selects {
    pub selects: &'static [RowSelect],
    /// A note beside the selects, from the source and the output it ran to.
    /// There is none while the output is empty.
    pub note: Option<fn(&str, &str) -> String>,
}

/// What the row has chosen, as a Tool's `compute` is handed it: the value of
/// each select, in the order of `selects`.
#[derive(Clone, Copy)]
pub struct Picks<'a>(&'a str);

impl<'a> Picks<'a> {
    /// What the string a `compute` is handed holds.
    pub fn of(chosen: &'a str) -> Self {
        Self(chosen)
    }

    /// The value of the select at `index`, `""` past the last.
    pub fn value(self, index: usize) -> &'a str {
        self.0.split(JOIN).nth(index).unwrap_or_default()
    }

    /// The values as one string: what a Tool that saves its controls turns
    /// its fields into.
    pub fn encode(values: &[&str]) -> String {
        values.join(JOIN.encode_utf8(&mut [0; 4]))
    }
}

impl RowSelect {
    pub(super) fn is_shown(&self, picks: Picks) -> bool {
        self.only_while
            .is_none_or(|(index, value)| picks.value(index) == value)
    }
}

/// The row with the label of the output it names.
pub(super) struct SelectsRow {
    pub(super) selects: Selects,
    pub(super) result_label: &'static str,
}

impl Controls for SelectsRow {
    fn initial(&self) -> String {
        let initials: Vec<&str> = self.selects.selects.iter().map(|s| s.initial).collect();
        Picks::encode(&initials)
    }

    fn label(&self, _: &str) -> String {
        self.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        let Selects { selects, note } = self.selects;
        let chosen = transform.choice();
        let picks = Picks::of(&chosen);
        let note = note.and_then(|note| {
            let rows = transform.settled_output()?;
            let output = &rows.first()?.value;
            (!output.is_empty()).then(|| note(&transform.source(), output))
        });
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                for (index, select) in selects.iter().copied().enumerate() {
                    if select.is_shown(picks) {
                        {select_field(select, index, picks.value(index), selects.len(), transform)}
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

/// One select under its label. A pick takes the values as they are when it is
/// made, not as they were when the row was drawn.
pub(super) fn select_field(
    select: RowSelect,
    index: usize,
    value: &str,
    count: usize,
    transform: Transform,
) -> Element {
    let id = format!("selects-{index}");
    let options = select
        .options
        .iter()
        .map(|choice| SelectOption::new(choice.value, choice.label))
        .collect::<Vec<_>>();
    rsx! {
        fieldset { key: "{id}", class: "flex min-w-40 grow flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: "{id}",
                id: "{id}-label",
                "{select.label}"
            }
            Select {
                id: id.clone(),
                options,
                value: Some(value.to_owned()),
                on_change: move |picked: String| {
                    let mut transform = transform;
                    let chosen = with_value(&transform.choice(), index, &picked, count);
                    transform.choose(chosen);
                },
            }
        }
    }
}

/// `chosen` with `value` picked in the select at `index`.
pub(super) fn with_value(chosen: &str, index: usize, value: &str, count: usize) -> String {
    let picks = Picks::of(chosen);
    let values: Vec<&str> = (0..count)
        .map(|at| if at == index { value } else { picks.value(at) })
        .collect();
    Picks::encode(&values)
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source is code and whose `text` output
    /// follows [`Selects`]: a row of selects, some of which show only while
    /// another holds a value. What they hold is saved with the source under
    /// `storage_key`, as the fields `F` the Tool names ([`Stored`]), and
    /// restored on mount.
    pub fn transformer_code_selects_saved<F: Stored>(
        tool: TransformerSelectsShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(Tool::from(tool), code_source, Some(saved::<F>(storage_key)))
    }
}

#[cfg(test)]
mod tests;
