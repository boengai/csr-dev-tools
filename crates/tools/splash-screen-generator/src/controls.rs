//! The controls row: `main`'s `renderControls`, a colour and a slider.

use dioxus::prelude::*;
use ui::components::color_input::ColorInput;
use ui::primitives::slider::Slider;
use ui::shells::generator::Edit;

use crate::Controls;

/// `Background Color` with its swatch and `#ffffff`, and `Image Scale (50%)`
/// as a slider from 10 to 100 in steps of 5.
pub(crate) fn draw_controls(controls: &Controls, edit: Callback<Edit<Controls>>) -> Element {
    rsx! {
        div { class: "flex shrink-0 flex-wrap items-end gap-6",
            div { class: "flex items-center gap-2",
                label { class: "text-body-sm text-gray-300", r#for: "bg-color", "Background Color" }
                ColorInput {
                    id: "bg-color",
                    aria_label: "Background Color",
                    value: controls.background.clone(),
                    on_input: move |hex: String| {
                        edit.call(Box::new(move |controls: &mut Controls| controls.background = hex));
                    },
                }
                span { class: "text-body-xs text-gray-500", "{controls.background}" }
            }
            div { class: "flex min-w-60 flex-col gap-1",
                Slider {
                    label: format!("Image Scale ({}%)", controls.image_scale),
                    min: 10.0,
                    max: 100.0,
                    step: 5.0,
                    value: controls.image_scale.clone(),
                    on_change: move |text: String| {
                        edit.call(Box::new(move |controls: &mut Controls| controls.image_scale = text));
                    },
                }
                span { class: "text-body-xs text-gray-500", "80% aligns with maskable safe zone" }
            }
        }
    }
}
