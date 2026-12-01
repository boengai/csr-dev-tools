//! The controls row, `main`'s `sourceToolbarSlot`: what a Tool lets its user
//! choose besides the mode, between the mode buttons and the status slot. Its
//! value reaches the conversion as text ([`ConvertWith`](super::ConvertWith)),
//! and a change runs the Tool at once, as `main`'s `recompute` does.
//!
//! Only the select is built. Escaped JSON's checkbox and AES's password each
//! add a constructor with the spec of its own control, and a [`Controls`] that
//! draws it, when the first of them is ported, so a Tool already ported never
//! changes. The row is reached through a function pointer, as the transformer's
//! is, so a Tool without a control holds none of its code.

use dioxus::prelude::*;

use super::mode::{ChosenMode, CodecProps, Convert, ConvertWith, Convertible};
use super::run::Codec;
use crate::primitives::select::{Select, SelectOption};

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

/// The controls row of a Tool: what it holds, and the function that draws it.
#[derive(Clone, Copy)]
pub(super) struct Controls {
    pub(super) select: &'static CodecSelect,
    pub(super) draw: Draw,
}

impl PartialEq for Controls {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.select, other.select) && std::ptr::fn_addr_eq(self.draw, other.draw)
    }
}

impl Controls {
    /// The value chosen when the Tool opens.
    pub(super) fn initial(&self) -> &'static str {
        self.select.initial
    }

    /// Whether the row shows in the mode with key `mode`.
    pub(super) fn shows_in(&self, mode: &str) -> bool {
        self.select.only_in.is_none_or(|only| only == mode)
    }
}

/// Draws the row: the control, the value chosen, and what a choice does.
pub(super) type Draw = fn(&CodecSelect, &str, Callback<String>) -> Element;

/// The row, with a select that has an option for each choice.
pub(super) fn select_controls(
    select: &CodecSelect,
    chosen: &str,
    on_choose: Callback<String>,
) -> Element {
    let options = select
        .options
        .iter()
        .map(|choice| SelectOption::new(choice.value, choice.label))
        .collect::<Vec<_>>();
    rsx! {
        div { class: "flex w-full items-end gap-4",
            Select {
                aria_label: select.name,
                options,
                value: Some(chosen.to_owned()),
                on_change: move |value| on_choose.call(value),
            }
        }
    }
}

/// Draws the controls row, if the Tool has one for the open mode. A Tool with
/// no control has a [`Convert`] and nothing to draw, so the code that draws one
/// is in the module of a Tool with a [`ConvertWith`] only.
pub(super) trait Row: Convertible {
    fn row(codec: &Codec<Self>, controls: Option<Controls>, mode: &str) -> Element;
}

impl Row for Convert {
    fn row(_codec: &Codec<Self>, _controls: Option<Controls>, _mode: &str) -> Element {
        VNode::empty()
    }
}

impl Row for ConvertWith {
    fn row(codec: &Codec<Self>, controls: Option<Controls>, mode: &str) -> Element {
        let mut codec = *codec;
        let on_choose = use_callback(move |value: String| codec.choose(value));
        match controls.filter(|row| row.shows_in(mode)) {
            Some(row) => (row.draw)(row.select, &codec.control(), on_choose),
            None => VNode::empty(),
        }
    }
}
