//! The list of colour stops: a header with the button that adds one, then a
//! row for each stop with its colour, its position and the button that takes
//! it away while more than two remain. The two buttons are drawn raw, as
//! `main` draws them: they are micro chips, smaller than `Button`'s small
//! size.

use dioxus::prelude::*;
use logic_gradient::{Gradient, POSITION_RANGE};
use ui::components::color_input::ColorInput;
use ui::primitives::slider::Slider;

/// The texts `main` draws, written through the render so that a test can read them.
const HEADER: &str = "Color Stops";
const ADD: &str = "+ Add Stop";
const REMOVE: &str = "✕";

/// The "Color Stops" header and the stops under it.
#[component]
pub(crate) fn Stops(
    gradient: Gradient,
    on_color: EventHandler<(usize, String)>,
    on_position: EventHandler<(usize, String)>,
    on_add: EventHandler<()>,
    on_remove: EventHandler<usize>,
) -> Element {
    let removable = gradient.can_remove();
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center justify-between",
                span { class: "text-body-sm font-medium text-gray-400", "{HEADER}" }
                button {
                    class: "text-xs rounded border border-gray-700 px-2 py-0.5 text-gray-400 hover:text-gray-100",
                    r#type: "button",
                    onclick: move |_| on_add.call(()),
                    "{ADD}"
                }
            }
            for (index, stop) in gradient.stops().iter().enumerate() {
                StopRow {
                    key: "{stop.id}",
                    index,
                    color: stop.color.clone(),
                    position: gradient.position_text(index),
                    removable,
                    on_color,
                    on_position,
                    on_remove,
                }
            }
        }
    }
}

/// One stop: its colour, its position, and its remove button. They are named
/// by the stop's number, counted from 1.
#[component]
fn StopRow(
    index: usize,
    color: String,
    position: String,
    removable: bool,
    on_color: EventHandler<(usize, String)>,
    on_position: EventHandler<(usize, String)>,
    on_remove: EventHandler<usize>,
) -> Element {
    let number = index + 1;
    rsx! {
        div { class: "flex items-center gap-3",
            ColorInput {
                aria_label: "Gradient stop {number} color",
                value: color,
                on_input: move |hex| on_color.call((index, hex)),
            }
            div { class: "flex-1",
                Slider {
                    label: "Position {number}",
                    min: POSITION_RANGE.0,
                    max: POSITION_RANGE.1,
                    value: position,
                    on_change: move |text| on_position.call((index, text)),
                }
            }
            if removable {
                button {
                    class: "text-xs rounded border border-gray-700 px-2 py-0.5 text-error hover:text-error/80",
                    r#type: "button",
                    "aria-label": "Remove stop {number}",
                    onclick: move |_| on_remove.call(index),
                    "{REMOVE}"
                }
            }
        }
    }
}
