//! A name field and a row of toggles, `main`'s `renderControls` for JSON to
//! TypeScript: the "Root Name" field, then `interface` and `type` (one is
//! pressed) and `optional?`, all on one row above the status slot. A press runs
//! the Tool at once; the name is debounced like the source, as `main`'s
//! `setFields` is.
//!
//! What the row holds is one `String`, the name and then a `1` or a `0` for
//! each flag ([`Picked`]), so no new `Signal` or `Callback` type reaches a
//! Tool's module (the options row is held the same way). A Tool that saves its
//! controls has them saved with its source ([`Stored`]).

use dioxus::prelude::*;
use registry::StorageKey;

use super::controls::Controls;
use super::keyed::JOIN;
use super::kind::{Compute, Text};
use super::options::{Picked, toggles_of};
use super::run::Transform;
use super::tool::Tool;
use super::{Kind, Stored, saved};
use crate::components::text_field::TextField;
use crate::components::toggle_button::ToggleButton;
use crate::entry::{ToolView, Transformer};

/// The name field, `main`'s `FieldForm` with `type="text"`.
#[derive(Clone, Copy)]
pub struct NameField {
    pub label: &'static str,
    /// The input's `name`, which the specs find it by.
    pub name: &'static str,
    pub placeholder: &'static str,
    /// What the field holds when the Tool opens.
    pub initial: &'static str,
}

/// What a press does to the flags.
#[derive(Clone, Copy)]
pub enum Press {
    /// Flips the flag at the index: a toggle that is on or off.
    Flip(usize),
    /// Sets the flag at the index to the value, and is pressed while it holds
    /// it: one of two buttons that exclude each other.
    Set(usize, bool),
}

/// One button of the row.
#[derive(Clone, Copy)]
pub struct Toggle {
    pub label: &'static str,
    /// What names the button, since its text is shorter ("Emit type aliases").
    pub aria_label: &'static str,
    pub press: Press,
}

/// What a name-and-toggles row holds.
#[derive(Clone, Copy)]
pub struct NameToggles {
    pub name: NameField,
    /// The buttons, in the order the row draws them.
    pub toggles: &'static [Toggle],
    /// What each flag holds when the Tool opens.
    pub initial: &'static [bool],
}

/// The props of a `text` output with [`NameToggles`]: a name field and a row of
/// toggles above the status slot. Its `compute` takes the source and what the
/// row has chosen, which [`Picked`] reads (`option` is the name). A press runs
/// the Tool at once, and a typed name once the user pauses.
pub struct TransformerNameTogglesShellProps {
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
    pub controls: NameToggles,
    /// The text for a source that is not blank and what the row has chosen, or
    /// why there is none.
    pub compute: fn(&str, &str) -> Result<String, String>,
}

/// The row with the label of the output it names.
struct NameTogglesRow {
    controls: NameToggles,
    result_label: &'static str,
}

impl Controls for NameTogglesRow {
    fn initial(&self) -> String {
        Picked::encode(self.controls.name.initial, self.controls.initial)
    }

    fn label(&self, _: &str) -> String {
        self.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        let NameToggles {
            name,
            toggles,
            initial,
        } = self.controls;
        let chosen = transform.choice();
        let picked = Picked::of(&chosen);
        let count = initial.len();
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                div { class: "w-full sm:w-48",
                    TextField {
                        label: name.label,
                        name: name.name,
                        placeholder: name.placeholder,
                        value: picked.option().to_owned(),
                        on_input: move |text: String| {
                            let mut transform = transform;
                            let chosen = transform.choice();
                            transform.choose_later(with_name(&chosen, &text, count));
                        },
                    }
                }
                div { class: "flex flex-wrap gap-2",
                    for toggle in toggles.iter().copied() {
                        ToggleButton {
                            key: "{toggle.label}",
                            aria_label: toggle.aria_label.to_owned(),
                            pressed: is_pressed(picked, toggle.press),
                            on_click: move |()| {
                                let mut transform = transform;
                                let chosen = transform.choice();
                                transform.choose(with_press(&chosen, toggle.press, count));
                            },
                            "{toggle.label}"
                        }
                    }
                }
            }
        }
    }
}

/// Whether the button of `press` is pressed.
fn is_pressed(picked: Picked, press: Press) -> bool {
    match press {
        Press::Flip(index) => picked.is_on(index),
        Press::Set(index, value) => picked.is_on(index) == value,
    }
}

/// `chosen` with the name typed. The separator is no part of a name, so it is
/// dropped from what is typed.
fn with_name(chosen: &str, name: &str, count: usize) -> String {
    let name: String = name.chars().filter(|&ch| ch != JOIN).collect();
    Picked::encode(&name, &toggles_of(chosen, count))
}

/// `chosen` after `press`. A press takes the flags as they are when it is made,
/// not as they were when the row was drawn, so two presses before a redraw both
/// stand.
fn with_press(chosen: &str, press: Press, count: usize) -> String {
    let mut on = toggles_of(chosen, count);
    let (index, value) = match press {
        Press::Flip(index) => (index, on.get(index).map(|flag| !flag)),
        Press::Set(index, value) => (index, Some(value)),
    };
    if let (Some(flag), Some(value)) = (on.get_mut(index), value) {
        *flag = value;
    }
    Picked::encode(Picked::of(chosen).option(), &on)
}

impl From<TransformerNameTogglesShellProps> for Tool {
    fn from(props: TransformerNameTogglesShellProps) -> Self {
        let row = NameTogglesRow {
            controls: props.controls,
            result_label: props.result_label,
        };
        Self {
            result_label: String::new(),
            draw: Text::DRAW,
            compute: Compute::Chosen(props.compute),
            controls: Some(super::controls::ControlSet::new(row)),
            title: props.title,
            description: props.description,
            trigger_label: props.trigger_label,
            source_label: props.source_label,
            source_placeholder: props.source_placeholder,
            result_placeholder: props.result_placeholder,
            source_button: None,
            notices: None,
            second: None,
        }
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view whose source is code and whose `text` output
    /// follows [`NameToggles`]: a name field and a row of buttons. What they
    /// hold is saved with the source under `storage_key`, as the fields `F`
    /// the Tool names ([`Stored`]), and restored on mount.
    pub fn transformer_code_name_toggles_saved<F: Stored>(
        tool: TransformerNameTogglesShellProps,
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
