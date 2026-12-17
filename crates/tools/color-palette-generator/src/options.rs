//! The options a person sets, and how they are drawn.

use dioxus::prelude::*;
use logic_color_palette::Harmony;
use serde::{Deserialize, Serialize};
use ui::components::color_input::{ColorInput, ColorInputSize};
use ui::components::copy_button::CopyButton;
use ui::components::text_field::TextField;
use ui::primitives::select::{Select, SelectOption};
use ui::shells::generator::Edit;

/// What is saved under the Tool's key, in the order `main` saves it. A harmony
/// that is none of the five is not an option, and takes the default.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Palette {
    pub(crate) harmony: Harmony,
    pub(crate) hex: String,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            harmony: Harmony::Analogous,
            hex: "#3b82f6".to_owned(),
        }
    }
}

/// What the picker is given: `#rrggbb`, the only form it takes. A short hex is
/// written out, and anything else is black, as `main`'s `toPickerHex`.
pub(crate) fn picker_hex(hex: &str) -> String {
    let black = || "#000000".to_owned();
    // Only three or six digits are a colour, so a longer text is not read.
    let Some(digits) = hex.strip_prefix('#').filter(|d| matches!(d.len(), 3 | 6)) else {
        return black();
    };
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return black();
    }
    match digits.as_bytes() {
        [r, g, b] => {
            let (r, g, b) = (char::from(*r), char::from(*g), char::from(*b));
            format!("#{r}{r}{g}{g}{b}{b}")
        }
        _ => hex.to_owned(),
    }
}

/// The picker, the hex box with a Copy for the hex, and the harmony. The picker
/// and the box are typed: a colour dragged across the picker would otherwise
/// make a palette for each step.
pub(crate) fn draw(
    options: &Palette,
    set: Callback<Edit<Palette>>,
    type_in: Callback<Edit<Palette>>,
) -> Element {
    let hexes =
        move |hex: String| type_in.call(Box::new(move |options: &mut Palette| options.hex = hex));
    let harmonies = Harmony::ALL
        .iter()
        .map(|(_, key, label)| SelectOption::new(*key, *label))
        .collect::<Vec<_>>();
    rsx! {
        ColorInput {
            aria_label: "Color picker",
            size: ColorInputSize::Full,
            value: picker_hex(&options.hex),
            on_input: hexes,
        }
        TextField {
            label: "Hex Color",
            name: "hex-color",
            placeholder: "#3b82f6",
            value: options.hex.clone(),
            on_input: hexes,
            suffix: rsx! {
                CopyButton { label: "Hex", value: options.hex.clone() }
            },
        }
        Select {
            aria_label: "Harmony type",
            options: harmonies,
            value: Some(options.harmony.key().to_owned()),
            on_change: move |key: String| {
                if let Some(harmony) = Harmony::from_key(&key) {
                    set.call(Box::new(move |options: &mut Palette| options.harmony = harmony));
                }
            },
        }
    }
}
