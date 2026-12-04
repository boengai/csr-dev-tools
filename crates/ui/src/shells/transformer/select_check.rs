//! A select and a checkbox, `main`'s `renderControls` for YAML Formatter: the
//! "Indent" select, then the "Sort Keys" box in a `label`, on one row above the
//! status slot. A pick or a click runs the Tool at once.
//!
//! What the row holds is one `String`, the select's value and then a `1` or a
//! `0` for the box ([`Picked`], the options row is held the same way), so no
//! new `Signal` or `Callback` type reaches a Tool's module. A Tool that saves
//! its controls has them saved with its source ([`Stored`]).

use dioxus::prelude::*;
use registry::StorageKey;

use super::controls::{ControlSet, Controls};
use super::kind::{Compute, Kind, Text};
use super::options::Picked;
use super::run::Transform;
use super::selects::{RowSelect, select_field, with_value};
use super::tool::{Tool, controlled_tool};
use super::{Stored, saved};
use crate::entry::{ToolView, Transformer};
use crate::primitives::checkbox::Checkbox;

/// The box, off when the Tool opens.
#[derive(Clone, Copy)]
pub struct RowCheck {
    /// What the box is for ("Sort Keys"): the text of the `label` around it,
    /// which names it.
    pub label: &'static str,
    /// The box's `id`, which the `label` names, `main`'s `htmlFor`.
    pub id: &'static str,
}

/// What a select-and-checkbox row holds.
#[derive(Clone, Copy)]
pub struct SelectCheck {
    pub select: RowSelect,
    pub check: RowCheck,
}

/// The props of a `text` output with a [`SelectCheck`]: a select and a box
/// above the status slot. Its `compute` takes the source and what the row has
/// chosen, which [`Picked`] reads (`option` is the select's value, `is_on(0)`
/// the box). A pick or a click runs the Tool at once.
pub struct TransformerSelectCheckShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy button.
    pub result_label: &'static str,
    pub result_placeholder: String,
    pub controls: SelectCheck,
    /// The text for a source that is not blank and what the row has chosen, or
    /// why there is none.
    pub compute: fn(&str, &str) -> Result<String, String>,
}

/// The row with the label of the output it names.
struct SelectCheckRow {
    controls: SelectCheck,
    result_label: &'static str,
}

/// Where each value sits in what the row holds.
const SELECT: usize = 0;
const CHECK: usize = 1;

impl Controls for SelectCheckRow {
    fn initial(&self) -> String {
        Picked::encode(self.controls.select.initial, &[false])
    }

    fn label(&self, _: &str) -> String {
        self.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        let SelectCheck { select, check } = self.controls;
        let chosen = transform.choice();
        let picked = Picked::of(&chosen);
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                {select_field(select, SELECT, picked.option(), 2, transform)}
                label {
                    class: "flex cursor-pointer items-center gap-2 pb-2 text-body-xs text-gray-400",
                    r#for: check.id,
                    Checkbox {
                        checked: picked.is_on(0),
                        id: check.id,
                        on_change: move |on: bool| {
                            let mut transform = transform;
                            let chosen = with_value(&transform.choice(), CHECK, flag(on), 2);
                            transform.choose(chosen);
                        },
                    }
                    "{check.label}"
                }
            }
        }
    }
}

/// How the row holds a box.
fn flag(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

impl From<TransformerSelectCheckShellProps> for Tool {
    fn from(props: TransformerSelectCheckShellProps) -> Self {
        let row = SelectCheckRow {
            controls: props.controls,
            result_label: props.result_label,
        };
        controlled_tool!(props, Compute::Chosen(props.compute), row)
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source is code and whose `text` output
    /// follows a [`SelectCheck`]: a select and a box. What they hold is saved
    /// with the source under `storage_key`, as the fields `F` the Tool names
    /// ([`Stored`]), and restored on mount.
    pub fn transformer_code_select_check_saved<F: Stored>(
        tool: TransformerSelectCheckShellProps,
        storage_key: StorageKey,
    ) -> Self {
        Self::shell(
            Tool::from(tool),
            super::source::code_source,
            Some(saved::<F>(storage_key)),
        )
    }
}

#[cfg(test)]
mod tests;
