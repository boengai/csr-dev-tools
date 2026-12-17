//! The controls row, `main`'s `sourceToolbarSlot`: what a Tool lets its user
//! choose besides the mode, between the mode buttons and the status slot. Its
//! value reaches the conversion as text ([`ConvertWith`](super::ConvertWith)),
//! and a change runs the Tool at once, as `main`'s `recompute` does.
//!
//! A select, a checkbox and a password are built, the password in
//! [`password`]. Each has a constructor with the spec of its own control, and a
//! [`Control`] that draws it, so a Tool already ported never changes. The row
//! is reached through a [`Control`], whose code only the Tools that build one
//! hold, as the transformer's choice row is, so a Tool without a control holds
//! none of it.

use dioxus::prelude::*;

pub use self::password::{CodecPassword, CodecPasswordProps};

use super::mode::{
    ChosenMode, CodecProps, Convert, ConvertAsync, ConvertNoted, ConvertWith, Convertible,
};
use super::run::{Behaviour, Codec};
use crate::components::tool_status::ToolStatus;
use crate::primitives::checkbox::Checkbox;
use crate::primitives::select::{Select, SelectOption};

mod password;

/// One option of a select: `value` is what the conversion is handed, `label`
/// what the user reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SelectChoice {
    /// Not empty: the select shows its placeholder, and not the label, for an
    /// empty value.
    pub value: &'static str,
    pub label: &'static str,
}

/// A select in the controls row, `main`'s `SelectInput` in `sourceToolbarSlot`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CodecSelect {
    /// Names the select ("Entity encoding mode"): `main`'s `aria-label`.
    pub name: &'static str,
    /// The options, in the order the list shows them.
    pub options: &'static [SelectChoice],
    /// The `value` chosen when the Tool opens. It is one of `options`. The
    /// choice is kept for as long as the Tool is open, over a mode switch and
    /// a reset, and is not saved, as on `main`.
    pub initial: &'static str,
    /// The key of the one mode the select shows in, as `main` shows HTML
    /// entity's only while it encodes. `None` shows it in every mode. The
    /// choice is held in a mode that does not show it, and its conversion is
    /// still handed it: it ignores it.
    pub only_in: Option<&'static str>,
}

/// What a Codec Tool with a select hands its shell: [`CodecProps`], with the
/// select, and a conversion that takes the value chosen.
#[derive(Clone, Copy, PartialEq)]
pub struct CodecSelectProps {
    pub description: Option<&'static str>,
    pub mode_key: registry::StorageKey,
    pub modes: &'static [ChosenMode],
    pub select: &'static CodecSelect,
}

impl CodecSelectProps {
    pub(super) fn tool(self) -> CodecProps<super::ConvertWith> {
        CodecProps {
            description: self.description,
            mode_key: self.mode_key,
            modes: self.modes,
        }
    }
}

/// A checkbox in the controls row, `main`'s `CheckboxInput` in a `label` in
/// `sourceToolbarSlot`. The conversion is handed [`CHECKED`] while it is
/// checked and [`UNCHECKED`] while it is not.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CodecCheckbox {
    /// What the box is for ("Double Escape"): the text of the `label` around
    /// it, which names it.
    pub label: &'static str,
    /// The box's `id`, which the `label` names, `main`'s `htmlFor`.
    pub id: &'static str,
    /// Whether it is checked when the Tool opens. The state is kept for as
    /// long as the Tool is open, over a mode switch and a reset, and is not
    /// saved, as on `main`.
    pub initial: bool,
    /// The key of the one mode the box shows in, as `main` shows Escaped
    /// JSON's only while it stringifies. `None` shows it in every mode. The
    /// state is held in a mode that does not show it, and its conversion is
    /// still handed it: it ignores it.
    pub only_in: Option<&'static str>,
}

/// What a checked checkbox hands the conversion as the control's value.
pub const CHECKED: &str = "true";
/// What an unchecked one does.
pub const UNCHECKED: &str = "false";

/// What a Codec Tool with a checkbox hands its shell: [`CodecProps`], with the
/// checkbox, and a conversion that takes whether it is checked.
#[derive(Clone, Copy, PartialEq)]
pub struct CodecCheckboxProps {
    pub description: Option<&'static str>,
    pub mode_key: registry::StorageKey,
    pub modes: &'static [ChosenMode],
    pub checkbox: &'static CodecCheckbox,
}

impl CodecCheckboxProps {
    pub(super) fn tool(self) -> CodecProps<super::ConvertWith> {
        CodecProps {
            description: self.description,
            mode_key: self.mode_key,
            modes: self.modes,
        }
    }
}

/// A control of the row: its first value, the one mode it shows in, and what
/// it draws. Each kind implements it, so the code that draws a kind is held by
/// the Tools that have one.
pub(super) trait Control {
    /// The value chosen when the Tool opens.
    fn initial(&self) -> &'static str;
    /// The one mode the control shows in, or every mode.
    fn only_in(&self) -> Option<&'static str>;
    /// Draws it, showing the value chosen, and calling `on_choose` with what a
    /// choice makes the value.
    fn draw(&self, chosen: &str, on_choose: Callback<String>) -> Element;
    /// How the control behaves beyond holding a value. A select and a checkbox
    /// run the Tool at once and keep their choice for as long as the Tool is
    /// open.
    fn behaviour(&self) -> Behaviour {
        Behaviour::default()
    }
}

impl Control for CodecSelect {
    fn initial(&self) -> &'static str {
        self.initial
    }

    fn only_in(&self) -> Option<&'static str> {
        self.only_in
    }

    fn draw(&self, chosen: &str, on_choose: Callback<String>) -> Element {
        let options = self
            .options
            .iter()
            .map(|choice| SelectOption::new(choice.value, choice.label))
            .collect::<Vec<_>>();
        rsx! {
            div { class: "flex w-full items-end gap-4",
                Select {
                    aria_label: self.name,
                    options,
                    value: Some(chosen.to_owned()),
                    on_change: move |value| on_choose.call(value),
                }
            }
        }
    }
}

impl Control for CodecCheckbox {
    fn initial(&self) -> &'static str {
        value_of(self.initial)
    }

    fn only_in(&self) -> Option<&'static str> {
        self.only_in
    }

    fn draw(&self, chosen: &str, on_choose: Callback<String>) -> Element {
        rsx! {
            div { class: "flex items-center gap-4",
                label {
                    class: "flex cursor-pointer items-center gap-2 text-body-xs text-gray-400",
                    r#for: self.id,
                    Checkbox {
                        checked: chosen == CHECKED,
                        id: self.id.to_owned(),
                        on_change: move |on| on_choose.call(value_of(on).to_owned()),
                    }
                    "{self.label}"
                }
            }
        }
    }
}

fn value_of(checked: bool) -> &'static str {
    if checked { CHECKED } else { UNCHECKED }
}

/// The controls row of a Tool: the control it has.
#[derive(Clone, Copy)]
pub(super) struct Controls(pub(super) &'static dyn Control);

impl PartialEq for Controls {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(self.0, other.0)
    }
}

impl Controls {
    /// The value chosen when the Tool opens.
    pub(super) fn initial(&self) -> &'static str {
        self.0.initial()
    }

    pub(super) fn behaviour(&self) -> Behaviour {
        self.0.behaviour()
    }

    /// Whether the row shows in the mode with key `mode`.
    pub(super) fn shows_in(&self, mode: &str) -> bool {
        self.0.only_in().is_none_or(|only| only == mode)
    }
}

/// Draws the controls row, if the Tool has one for the open mode. A Tool with
/// no control has a [`Convert`] and nothing to draw, so the code that draws one
/// is in the module of a Tool with a [`ConvertWith`] only.
pub(super) trait Row: Convertible {
    fn row(codec: &Codec<Self>, controls: Option<Controls>, mode: &str) -> Element;

    /// The status slot: the error, and for a Tool that warns, the notices
    /// beside the output. The one that says no more than the error is every
    /// other Tool's, so only a [`ConvertNoted`] holds the code that shows them.
    fn status(_codec: &Codec<Self>, error: Option<String>) -> Element {
        rsx! {
            ToolStatus { error }
        }
    }
}

impl Row for Convert {
    fn row(_codec: &Codec<Self>, _controls: Option<Controls>, _mode: &str) -> Element {
        VNode::empty()
    }
}

impl Row for ConvertNoted {
    fn row(_codec: &Codec<Self>, _controls: Option<Controls>, _mode: &str) -> Element {
        VNode::empty()
    }

    fn status(codec: &Codec<Self>, error: Option<String>) -> Element {
        rsx! {
            ToolStatus { error, notices: codec.notices() }
        }
    }
}

impl Row for ConvertWith {
    fn row(codec: &Codec<Self>, controls: Option<Controls>, mode: &str) -> Element {
        control_row(codec, controls, mode)
    }
}

impl Row for ConvertAsync {
    fn row(codec: &Codec<Self>, controls: Option<Controls>, mode: &str) -> Element {
        control_row(codec, controls, mode)
    }
}

/// Draws the control, if the Tool has one for the open mode.
fn control_row<F: Convertible>(
    codec: &Codec<F>,
    controls: Option<Controls>,
    mode: &str,
) -> Element {
    let mut codec = *codec;
    let on_choose = use_callback(move |value: String| codec.choose(value));
    match controls.filter(|row| row.shows_in(mode)) {
        Some(row) => row.0.draw(&codec.control(), on_choose),
        None => VNode::empty(),
    }
}
