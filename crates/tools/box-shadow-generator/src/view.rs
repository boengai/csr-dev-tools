//! What the Tool draws, in the order `main` lays it out: the five sliders, the
//! colour and the inset button, a dashed rule, the preview, and the CSS. The
//! preview's shadow and background are set as style properties (ADR-0034 §11),
//! which the browser parses as CSS values and ignores when they are not one;
//! no style string is ever built.

use dioxus::prelude::*;
use logic_box_shadow::{BoxShadow, Field};
use ui::components::color_input::ColorInput;
use ui::components::css_output_cell::CssOutputCell;
use ui::components::toggle_button::ToggleButton;
use ui::primitives::slider::Slider;

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    shadow: BoxShadow,
    background: String,
    on_field: EventHandler<(Field, String)>,
    on_color: EventHandler<String>,
    on_inset: EventHandler<()>,
    on_background: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            div { class: "flex shrink-0 flex-col gap-3",
                for field in Field::ALL {
                    Slider {
                        key: "{field.label()}",
                        label: field.label(),
                        min: field.range().0,
                        max: field.range().1,
                        value: shadow.text(field),
                        on_change: move |text| on_field.call((field, text)),
                    }
                }
                div { class: "flex items-center gap-4",
                    div { class: "flex items-center gap-2",
                        span { class: "text-gray-100", "Color" }
                        ColorInput {
                            aria_label: "Color",
                            value: shadow.color.clone(),
                            on_input: on_color,
                        }
                    }
                    ToggleButton {
                        aria_label: "Toggle inset shadow",
                        pressed: shadow.inset,
                        on_click: on_inset,
                        "Inset"
                    }
                }
            }
            div { class: "border-t-2 border-dashed border-gray-900" }
            Preview { css: shadow.css(), background, on_background }
            CssOutputCell { copy_label: "CSS box-shadow", value: shadow.declaration() }
        }
    }
}

/// The shadow over its background, with the picker for the background in the
/// corner. The box is white and has a thin border, as `main`'s has.
#[component]
fn Preview(css: String, background: String, on_background: EventHandler<String>) -> Element {
    rsx! {
        div {
            class: "relative flex items-center justify-center rounded-lg border border-gray-800 p-16",
            background_color: "{background}",
            div { class: "absolute top-2 right-2 flex items-center gap-1.5",
                span { class: "text-body-xs text-gray-500", "BG" }
                ColorInput {
                    aria_label: "BG",
                    value: background.clone(),
                    on_input: on_background,
                }
            }
            div {
                class: "h-32 w-48 rounded-lg border border-gray-200 bg-white",
                box_shadow: "{css}",
            }
        }
    }
}

#[cfg(test)]
mod tests;
