//! A row of presets, `main`'s `renderControls` for Cron Parser: one
//! `ToggleButton` for each, which sets the source and runs the Tool at once
//! (`setFieldsImmediate({ source })`). The one whose source the source holds
//! reads as pressed, so typing a preset's own text presses it.
//!
//! A Tool's module holds the row only if the Tool has one: the shell reaches it
//! through the Tool's [`Controls`], as it does a choice. Nothing is chosen, so
//! the row has no value of its own to keep.

use dioxus::prelude::*;
use registry::StorageKey;

use super::controls::{ControlSet, Controls};
use super::kind::Kind;
use super::run::Transform;
use super::tool::{Tool, TransformerProps};
use crate::components::toggle_button::ToggleButton;
use crate::entry::{ToolView, Transformer};
use crate::text::trim_js;

/// A source a Tool offers as a button.
#[derive(Clone, Copy)]
pub struct Preset {
    /// What the button says, and what names it: "Use preset: Every minute".
    pub label: &'static str,
    /// The source a press sets.
    pub source: &'static str,
}

/// What a Tool's presets row holds, in the order its buttons come.
#[derive(Clone, Copy)]
pub struct Presets(pub &'static [Preset]);

/// The row, with the label of the output it names.
struct PresetsRow {
    presets: Presets,
    result_label: String,
}

impl Controls for PresetsRow {
    fn initial(&self) -> String {
        String::new()
    }

    fn label(&self, _: &str) -> String {
        self.result_label.clone()
    }

    fn draw(&self, transform: Transform) -> Element {
        let source = transform.source();
        let source = trim_js(&source);
        rsx! {
            div { class: "flex flex-wrap items-end gap-4",
                div { class: "flex flex-wrap gap-2",
                    for (index, preset) in self.presets.0.iter().copied().enumerate() {
                        ToggleButton {
                            key: "{index}",
                            aria_label: format!("Use preset: {}", preset.label),
                            pressed: trim_js(preset.source) == source,
                            on_click: move |()| press(transform, preset),
                            "{preset.label}"
                        }
                    }
                }
            }
        }
    }
}

/// A press: the source becomes the preset's, which runs the Tool and saves it
/// at once.
fn press(mut transform: Transform, preset: Preset) {
    transform.replace(preset.source.to_owned());
}

impl Tool {
    /// This Tool with a [`Presets`] row above its status slot, which names the
    /// output as the Tool does.
    fn with_presets(self, presets: Presets) -> Self {
        let row = PresetsRow {
            presets,
            result_label: self.result_label.clone(),
        };
        Self {
            controls: Some(ControlSet::new(row)),
            ..self
        }
    }
}

impl ToolView<Transformer> {
    /// A Transformer Tool's view with a [`Presets`] row above the status slot,
    /// and a one-line `text` source that is saved under `storage_key` as
    /// [`transformer_saved`](Self::transformer_saved) saves it. It takes either
    /// output kind.
    pub fn transformer_saved_presets<K: Kind>(
        tool: TransformerProps<K>,
        storage_key: StorageKey,
        presets: Presets,
    ) -> Self {
        Self::shell(
            Tool::from(tool).with_presets(presets),
            super::text_source,
            Some(super::saved::<super::SourceOnly>(storage_key)),
        )
    }
}

#[cfg(test)]
mod tests;
