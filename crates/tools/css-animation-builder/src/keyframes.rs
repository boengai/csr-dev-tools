//! The keyframes: a card for each, with its six controls, and a button for
//! each percentage that has none.

use dioxus::prelude::*;
use logic_css_animation::{Animation, Field, MIN_STEPS, Step};
use ui::components::color_input::ColorInput;
use ui::primitives::slider::Slider;

use crate::view::Handlers;

/// The keyframes of a state, and the buttons that add one.
#[component]
pub(crate) fn Keyframes(animation: Animation, handlers: Handlers) -> Element {
    let removable = animation.steps().len() > MIN_STEPS;
    rsx! {
        div { class: "flex flex-col gap-3",
            h3 { class: "text-body-sm font-medium text-gray-300", "Keyframes" }
            for (index, step) in animation.steps().iter().enumerate() {
                Card {
                    key: "{step.percent}",
                    index,
                    step: step.clone(),
                    removable,
                    handlers: handlers.clone(),
                }
            }
            div { class: "flex flex-wrap gap-2",
                for percent in animation.addable() {
                    button {
                        key: "{percent}",
                        class: "rounded border border-gray-700 px-2 py-1 text-body-xs text-gray-400 hover:border-primary hover:text-primary",
                        r#type: "button",
                        onclick: move |_| handlers.add.call(percent),
                        "+ {percent}%"
                    }
                }
            }
        }
    }
}

/// One keyframe: its percentage, a button that removes it while there are
/// more than two, five sliders and a colour.
#[component]
fn Card(index: usize, step: Step, removable: bool, handlers: Handlers) -> Element {
    rsx! {
        div { class: "rounded border border-gray-800 bg-gray-950 p-3",
            div { class: "mb-2 flex items-center justify-between",
                span { class: "text-body-sm font-bold text-primary", "{step.percent}%" }
                if removable {
                    button {
                        class: "text-body-xs text-error hover:text-error/80",
                        r#type: "button",
                        "aria-label": "Remove keyframe {index + 1}",
                        onclick: move |_| handlers.remove.call(index),
                        "\u{2715}"
                    }
                }
            }
            div { class: "grid grid-cols-2 gap-2",
                for field in Field::ALL {
                    Slider {
                        key: "{field.label()}",
                        label: field.label(),
                        min: field.range().0,
                        max: field.range().1,
                        step: field.step(),
                        value: step.text(field),
                        on_change: move |text: String| handlers.step.call((index, field, text)),
                    }
                }
                div { class: "flex items-center gap-2",
                    span { class: "text-body-xs text-gray-400", "BG Color" }
                    ColorInput {
                        aria_label: "BG Color",
                        value: step.background_color.clone(),
                        on_input: move |color: String| handlers.color.call((index, color)),
                    }
                }
            }
        }
    }
}
