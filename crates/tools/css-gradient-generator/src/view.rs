//! What the Tool draws, in the order `main` lays it out: the type, the angle
//! of a linear gradient, the list of stops, a dashed rule, the preview, and
//! the CSS. The preview's gradient is set as a style property (ADR-0034 §11),
//! which the browser parses as a CSS value and ignores when it is not one; no
//! style string is ever built.

use dioxus::prelude::*;
use logic_gradient::{ANGLE_RANGE, Gradient, GradientType};
use ui::components::css_output_cell::CssOutputCell;
use ui::primitives::select::{Select, SelectOption};
use ui::primitives::slider::Slider;

use crate::stops::Stops;

/// The whole Tool for a state. What the visitor does is told to the handlers,
/// and the owner gives back a new state.
#[component]
pub(crate) fn Screen(
    gradient: Gradient,
    on_kind: EventHandler<String>,
    on_angle: EventHandler<String>,
    on_color: EventHandler<(usize, String)>,
    on_position: EventHandler<(usize, String)>,
    on_add: EventHandler<()>,
    on_remove: EventHandler<usize>,
) -> Element {
    let css = gradient.css();
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            div { class: "flex shrink-0 flex-col gap-3",
                KindSelect { kind: gradient.kind, on_kind }
                if gradient.kind == GradientType::Linear {
                    Slider {
                        label: "Angle",
                        min: ANGLE_RANGE.0,
                        max: ANGLE_RANGE.1,
                        value: gradient.angle_text(),
                        on_change: on_angle,
                    }
                }
                Stops {
                    gradient: gradient.clone(),
                    on_color,
                    on_position,
                    on_add,
                    on_remove,
                }
            }
            div { class: "border-t-2 border-dashed border-gray-900" }
            div {
                class: "flex h-48 items-center justify-center rounded-lg border border-gray-800",
                background_image: "{css}",
            }
            CssOutputCell {
                copy_label: "CSS gradient",
                value: Gradient::declaration_of(&css),
            }
        }
    }
}

/// The select of gradient types, named "Gradient type".
#[component]
fn KindSelect(kind: GradientType, on_kind: EventHandler<String>) -> Element {
    let options = GradientType::ALL
        .map(|kind| SelectOption::new(kind.value(), kind.label()))
        .to_vec();
    rsx! {
        Select {
            aria_label: "Gradient type",
            options,
            value: Some(kind.value().to_owned()),
            on_change: on_kind,
        }
    }
}

#[cfg(test)]
mod tests;
