//! What the Tool draws, in the order `main` lays it out: the switch for
//! asymmetric corners and a slider for each radius, a dashed rule, the
//! preview, and the CSS. The preview's radius and background are set as style
//! properties (ADR-0034 §11), which the browser parses as CSS values and
//! ignores when they are not one; no style string is ever built.

use dioxus::prelude::*;
use logic_border_radius::{Axis, BorderRadius, Corner, RANGE};
use ui::components::color_input::ColorInput;
use ui::components::css_output_cell::{CssOutputCell, CssOutputSize};
use ui::components::toggle_button::{ToggleButton, ToggleVariant};
use ui::primitives::slider::Slider;

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    radius: BorderRadius,
    background: String,
    on_field: EventHandler<(Corner, Axis, String)>,
    on_asymmetric: EventHandler<()>,
    on_background: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            div { class: "flex shrink-0 flex-col gap-3",
                div { class: "flex items-center gap-2",
                    ToggleButton {
                        pressed: radius.asymmetric,
                        variant: ToggleVariant::Subtle,
                        on_click: on_asymmetric,
                        "Asymmetric"
                    }
                }
                for corner in Corner::ALL {
                    div { key: "{corner.name()}", class: "flex flex-col gap-1",
                        CornerSliders {
                            radius: radius.clone(),
                            corner,
                            on_field,
                        }
                    }
                }
            }
            div { class: "border-t-2 border-dashed border-gray-900" }
            Preview { css: radius.css(), background, on_background }
            CssOutputCell {
                copy_label: "CSS",
                value: radius.declaration(),
                size: CssOutputSize::Compact,
            }
        }
    }
}

/// A corner's horizontal slider, and its vertical one while the corners are
/// asymmetric.
#[component]
fn CornerSliders(
    radius: BorderRadius,
    corner: Corner,
    on_field: EventHandler<(Corner, Axis, String)>,
) -> Element {
    let axes: &[Axis] = if radius.asymmetric {
        &[Axis::Horizontal, Axis::Vertical]
    } else {
        &[Axis::Horizontal]
    };
    rsx! {
        for axis in axes.iter().copied() {
            Slider {
                key: "{axis:?}",
                label: radius.label(corner, axis),
                min: RANGE.0,
                max: RANGE.1,
                value: radius.text(corner, axis),
                on_change: move |text| on_field.call((corner, axis, text)),
            }
        }
    }
}

/// The box with its radius over its background, with the picker for the
/// background in the corner. The box is white and has a thin border, as
/// `main`'s has.
#[component]
fn Preview(css: String, background: String, on_background: EventHandler<String>) -> Element {
    rsx! {
        div {
            class: "relative flex items-center justify-center rounded-lg border border-gray-800 p-16",
            background_color: "{background}",
            BackgroundPicker { background: background.clone(), on_background }
            div {
                class: "h-32 w-48 border border-gray-200 bg-white",
                border_radius: "{css}",
            }
        }
    }
}

/// The colour picker for the preview's background, named "BG". The caption
/// and the picker are one label, so a click on the caption opens the picker,
/// as `main`'s `<label htmlFor>` does.
#[component]
fn BackgroundPicker(background: String, on_background: EventHandler<String>) -> Element {
    rsx! {
        label { class: "absolute top-2 right-2 flex items-center gap-1.5",
            span { class: "text-body-xs text-gray-500", "BG" }
            ColorInput {
                aria_label: "BG",
                value: background,
                on_input: on_background,
            }
        }
    }
}

#[cfg(test)]
mod tests;
