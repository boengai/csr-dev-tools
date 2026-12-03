//! The options a person sets, and what each change to them does: `main`'s
//! `PlaceholderImageState` and its reducer (ADR-0008). The boxes are all text.
//! A hex box keeps what was typed, and the colour it stands for only once that
//! is a hex.

use logic_placeholder_image::{Preset, is_hex, picker_hex};
use serde::{Deserialize, Serialize};

/// What is saved under the Tool's key, in the order `main` saves it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Options {
    pub(crate) bg_color: String,
    pub(crate) bg_hex_input: String,
    pub(crate) height: String,
    pub(crate) text: String,
    pub(crate) text_color: String,
    pub(crate) text_hex_input: String,
    pub(crate) width: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            bg_color: "#cccccc".to_owned(),
            bg_hex_input: "#cccccc".to_owned(),
            height: "600".to_owned(),
            text: String::new(),
            text_color: "#666666".to_owned(),
            text_hex_input: "#666666".to_owned(),
            width: "800".to_owned(),
        }
    }
}

impl Options {
    /// `SET_PRESET`: both sides at once.
    pub(crate) fn set_preset(&mut self, preset: Preset) {
        self.width = preset.width.to_string();
        self.height = preset.height.to_string();
    }

    /// `SET_BG_PICKER`: the picker gives a colour that is known to be a hex.
    pub(crate) fn pick_background(&mut self, hex: String) {
        self.bg_hex_input.clone_from(&hex);
        self.bg_color = hex;
    }

    /// `SET_BG_HEX`.
    pub(crate) fn type_background(&mut self, text: String) {
        if is_hex(&text) {
            self.bg_color = picker_hex(&text);
        }
        self.bg_hex_input = text;
    }

    /// `SET_TEXT_COLOR_PICKER`.
    pub(crate) fn pick_text_color(&mut self, hex: String) {
        self.text_hex_input.clone_from(&hex);
        self.text_color = hex;
    }

    /// `SET_TEXT_COLOR_HEX`.
    pub(crate) fn type_text_color(&mut self, text: String) {
        if is_hex(&text) {
            self.text_color = picker_hex(&text);
        }
        self.text_hex_input = text;
    }
}

/// The preset whose value (`1200x630`) a pick gives.
pub(crate) fn preset_of(value: &str) -> Option<Preset> {
    logic_placeholder_image::PRESETS
        .into_iter()
        .find(|preset| preset_value(*preset) == value)
}

/// What a preset's option holds.
pub(crate) fn preset_value(preset: Preset) -> String {
    format!("{}x{}", preset.width, preset.height)
}
