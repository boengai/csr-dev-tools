//! A row of a range, selects and colour inputs above the status slot, for an
//! `image` output: `main`'s `renderControls` for QR Code Generator, a
//! `FieldForm` of `type="range"` (Size), a select (Error Correction) and two
//! `ColorInput`s (Foreground, Background). A pick runs the Tool at once; the
//! range is debounced like the source, as `main`'s `setFields` is.
//!
//! What the row holds is one `String`, each control's value in order and
//! joined by [`JOIN`](super::keyed::JOIN) ([`Picks`]), so no new `Signal` or
//! `Callback` type reaches a Tool's module (the selects row is held the same
//! way). A Tool whose module does not name this row does not carry it.

use dioxus::prelude::*;

use super::controls::{ControlSet, Controls};
use super::image::TransformerImage;
use super::kind::{Compute, ImageKind};
use super::run::Transform;
use super::selects::{Picks, RowSelect, select_field, with_value};
use super::source::text_source;
use super::tool::Tool;
use crate::components::color_input::ColorInput;
use crate::entry::{ToolView, Transformer};
use crate::primitives::slider::Slider;

/// A slider, `main`'s `FieldForm` of `type="range"`. Its label shows the value
/// (`Size: 256px`), and a number box sits beside the range.
#[derive(Clone, Copy)]
pub struct RowRange {
    /// Shown above the slider with the value and `unit` ("Size").
    pub label: &'static str,
    /// Written after the value in the label ("px").
    pub unit: &'static str,
    pub min: u32,
    pub max: u32,
    /// The value when the Tool opens, from `min` to `max`.
    pub initial: u32,
}

/// A colour input, `main`'s `ColorInput` under a label.
#[derive(Clone, Copy)]
pub struct RowColor {
    /// Shown above the input, and what names it ("Foreground").
    pub label: &'static str,
    /// The colour when the Tool opens, `#rrggbb`.
    pub initial: &'static str,
}

/// One control of the row. A value is the text a control holds: a range's
/// number, a select's `value`, a colour's `#rrggbb`.
#[derive(Clone, Copy)]
pub enum Adjust {
    Range(RowRange),
    Select(RowSelect),
    Color(RowColor),
}

impl Adjust {
    fn initial(self) -> String {
        match self {
            Self::Range(range) => range.initial.to_string(),
            Self::Select(select) => select.initial.to_owned(),
            Self::Color(color) => color.initial.to_owned(),
        }
    }
}

/// The props of an `image` output with an [`Adjust`] row, `main`'s
/// `renderControls` for QR Code Generator. Its `compute` takes the source and
/// what the row holds, which [`Picks`] reads: each control's value, in the
/// order of `adjustments`. The output kind is the one the constructor names
/// ([`ToolView::transformer_adjust`]).
pub struct TransformerAdjustShellProps {
    pub title: String,
    pub description: Option<String>,
    /// The tile's button that opens the Tool.
    pub trigger_label: &'static str,
    pub source_label: String,
    /// A sample input.
    pub source_placeholder: String,
    /// Names the output, and its Copy and Download buttons.
    pub result_label: &'static str,
    pub result_placeholder: String,
    pub adjustments: &'static [Adjust],
    /// The image for a source that is not blank and what the row holds, or why
    /// there is none. The reason shows in the status slot, never in a toast.
    pub compute: fn(&str, &str) -> Result<TransformerImage, String>,
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view, its source a one-line `text` field and its
    /// output an image of the kind `K` ([`Image`](super::Image) or
    /// [`ImageWithText`](super::ImageWithText)), with an [`Adjust`] row above
    /// the status slot. It saves nothing.
    pub fn transformer_adjust<K: ImageKind>(tool: TransformerAdjustShellProps) -> Self {
        Self::shell(adjust_tool::<K>(tool), text_source, None)
    }
}

/// What the shell takes of the props.
fn adjust_tool<K: ImageKind>(props: TransformerAdjustShellProps) -> Tool {
    Tool {
        title: props.title,
        description: props.description,
        trigger_label: props.trigger_label,
        source_label: props.source_label,
        source_placeholder: props.source_placeholder,
        result_label: String::new(),
        result_placeholder: props.result_placeholder,
        compute: Compute::ChosenImage(props.compute),
        draw: K::DRAW,
        controls: Some(ControlSet::new(AdjustRow {
            adjustments: props.adjustments,
            result_label: props.result_label,
        })),
        source_button: None,
        notices: None,
        second: None,
    }
}

/// The row, with the label of the output it names.
struct AdjustRow {
    adjustments: &'static [Adjust],
    result_label: &'static str,
}

impl Controls for AdjustRow {
    fn initial(&self) -> String {
        let initials: Vec<String> = self
            .adjustments
            .iter()
            .map(|adjust| adjust.initial())
            .collect();
        let initials: Vec<&str> = initials.iter().map(String::as_str).collect();
        Picks::encode(&initials)
    }

    fn label(&self, _: &str) -> String {
        self.result_label.to_owned()
    }

    fn draw(&self, transform: Transform) -> Element {
        let chosen = transform.choice();
        let picks = Picks::of(&chosen);
        let count = self.adjustments.len();
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                for (index, adjust) in self.adjustments.iter().copied().enumerate() {
                    {control(adjust, index, picks, count, transform)}
                }
            }
        }
    }
}

/// One control, over the value it holds.
fn control(
    adjust: Adjust,
    index: usize,
    picks: Picks,
    count: usize,
    transform: Transform,
) -> Element {
    let value = picks.value(index);
    match adjust {
        Adjust::Range(range) => range_field(range, index, value, count, transform),
        Adjust::Select(select) if select.is_shown(picks) => {
            select_field(select, index, value, count, transform)
        }
        Adjust::Select(_) => rsx! {},
        Adjust::Color(color) => color_field(color, index, value, count, transform),
    }
}

/// The slider, debounced: dragging it fires a change per frame, and each
/// redraw of an image is large. The label still tracks the thumb.
fn range_field(
    range: RowRange,
    index: usize,
    value: &str,
    count: usize,
    transform: Transform,
) -> Element {
    rsx! {
        div { key: "adjust-{index}", class: "w-48",
            Slider {
                label: format!("{}: {value}{}", range.label, range.unit),
                min: f64::from(range.min),
                max: f64::from(range.max),
                value: value.to_owned(),
                on_change: move |text: String| {
                    let mut transform = transform;
                    let chosen = with_value(&transform.choice(), index, &text, count);
                    transform.choose_later(chosen);
                },
            }
        }
    }
}

/// A colour input under its label, which opens it when pressed.
fn color_field(
    color: RowColor,
    index: usize,
    value: &str,
    count: usize,
    transform: Transform,
) -> Element {
    let id = format!("adjust-{index}");
    rsx! {
        div { key: "{id}", class: "flex flex-col gap-1",
            label {
                class: "text-body-sm font-medium text-gray-400",
                r#for: "{id}",
                "{color.label}"
            }
            ColorInput {
                id: id.clone(),
                aria_label: color.label,
                value: value.to_owned(),
                on_input: move |hex: String| {
                    let mut transform = transform;
                    let chosen = with_value(&transform.choice(), index, &hex, count);
                    transform.choose(chosen);
                },
            }
        }
    }
}

#[cfg(test)]
mod tests;
