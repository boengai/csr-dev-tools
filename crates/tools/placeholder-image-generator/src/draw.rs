//! The options, drawn: the size, the presets, the two colours and the text.

use dioxus::prelude::*;
use logic_placeholder_image::{PRESETS, picker_hex};
use ui::components::color_input::ColorInput;
use ui::components::text_field::TextField;
use ui::primitives::select::{Select, SelectOption};
use ui::shells::generator::Edit;

use crate::options::{Options, preset_of, preset_value};

/// The size, a preset, the colours and the text. A pick and a preset set at
/// once; what is typed waits for a pause (`dispatch` and `dispatchTyped`).
pub(crate) fn draw(
    options: &Options,
    set: Callback<Edit<Options>>,
    type_in: Callback<Edit<Options>>,
) -> Element {
    let shown = |text: &str, default: &str| if text.is_empty() { default } else { text }.to_owned();
    let hint = format!(
        "{}x{}",
        shown(&options.width, "800"),
        shown(&options.height, "600")
    );
    rsx! {
        Sizes {
            width: options.width.clone(),
            height: options.height.clone(),
            set,
            type_in,
        }
        Colors { options: options.clone(), set, type_in }
        TextField {
            label: "Custom Text",
            name: "placeholder-text",
            placeholder: hint,
            value: options.text.clone(),
            on_input: move |text: String| {
                type_in.call(Box::new(move |options: &mut Options| options.text = text));
            },
        }
    }
}

/// The two sides, and the presets that set both.
#[component]
fn Sizes(
    width: String,
    height: String,
    set: Callback<Edit<Options>>,
    type_in: Callback<Edit<Options>>,
) -> Element {
    let presets = PRESETS
        .iter()
        .map(|preset| {
            let label = format!("{} ({})", preset.label, preset_value(*preset));
            SelectOption::new(preset_value(*preset), label)
        })
        .collect::<Vec<_>>();
    rsx! {
        div { class: "flex gap-3",
            TextField {
                label: "Width",
                name: "placeholder-width",
                placeholder: "800",
                value: width,
                on_input: move |text: String| {
                    type_in.call(Box::new(move |options: &mut Options| options.width = text));
                },
            }
            TextField {
                label: "Height",
                name: "placeholder-height",
                placeholder: "600",
                value: height,
                on_input: move |text: String| {
                    type_in.call(Box::new(move |options: &mut Options| options.height = text));
                },
            }
        }
        Select {
            aria_label: "Preset size",
            placeholder: "Preset sizes",
            options: presets,
            value: None::<String>,
            on_change: move |value: String| {
                if let Some(preset) = preset_of(&value) {
                    set.call(Box::new(move |options: &mut Options| options.set_preset(preset)));
                }
            },
        }
    }
}

/// The background and the text colour.
#[component]
fn Colors(
    options: Options,
    set: Callback<Edit<Options>>,
    type_in: Callback<Edit<Options>>,
) -> Element {
    rsx! {
        ColorRow {
            label: "Background Color",
            id: "placeholder-bg-color",
            hex_label: "Background hex value",
            hex_name: "placeholder-bg-hex",
            hint: "#cccccc",
            color: options.bg_color.clone(),
            typed: options.bg_hex_input.clone(),
            on_pick: move |hex: String| {
                set.call(Box::new(move |options: &mut Options| options.pick_background(hex)));
            },
            on_type: move |text: String| {
                type_in
                    .call(Box::new(move |options: &mut Options| options.type_background(text)));
            },
        }
        ColorRow {
            label: "Text Color",
            id: "placeholder-text-color",
            hex_label: "Text color hex value",
            hex_name: "placeholder-text-color-hex",
            hint: "#666666",
            color: options.text_color.clone(),
            typed: options.text_hex_input.clone(),
            on_pick: move |hex: String| {
                set.call(Box::new(move |options: &mut Options| options.pick_text_color(hex)));
            },
            on_type: move |text: String| {
                type_in
                    .call(Box::new(move |options: &mut Options| options.type_text_color(text)));
            },
        }
    }
}

/// A colour: its name, the picker and the hex box beside it. The picker takes
/// `#rrggbb` only, so it is given the colour written out; the box shows what
/// was typed.
#[component]
fn ColorRow(
    label: &'static str,
    id: &'static str,
    hex_label: &'static str,
    hex_name: &'static str,
    hint: &'static str,
    color: String,
    typed: String,
    on_pick: EventHandler<String>,
    on_type: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            label { class: "text-body-sm font-medium text-gray-400", r#for: id, "{label}" }
            div { class: "flex items-center gap-2",
                ColorInput {
                    id,
                    aria_label: label,
                    value: picker_hex(&color),
                    on_input: on_pick,
                }
                TextField {
                    label: "",
                    aria_label: hex_label,
                    name: hex_name,
                    placeholder: hint,
                    value: typed,
                    on_input: on_type,
                }
            }
        }
    }
}
