//! The settings under the keyframes: the duration, the timing function, the
//! iteration count, the direction and the fill mode.

use dioxus::prelude::*;
use logic_css_animation::{
    Animation, DURATION_RANGE, DURATION_STEP, Direction, Fill, ITERATIONS_MAX_LEN, Timing,
};
use ui::components::text_field::TextField;
use ui::primitives::select::{Select, SelectOption};
use ui::primitives::slider::Slider;

use crate::view::Handlers;

/// The settings of a state.
#[component]
pub(crate) fn Settings(animation: Animation, handlers: Handlers) -> Element {
    let config = animation.config();
    rsx! {
        div { class: "flex flex-col gap-3",
            h3 { class: "text-body-sm font-medium text-gray-300", "Settings" }
            Slider {
                label: "Duration (s)",
                min: DURATION_RANGE.0,
                max: DURATION_RANGE.1,
                step: DURATION_STEP,
                value: animation.duration_text(),
                on_change: handlers.duration,
            }
            KeywordSelect {
                label: "Timing Function",
                id: "anim-timing",
                values: Timing::ALL.iter().map(|k| k.value()).collect::<Vec<_>>(),
                value: config.timing.value(),
                on_change: handlers.timing,
            }
            TextField {
                label: "Iteration Count",
                name: "anim-iterations",
                placeholder: "1 or infinite",
                value: config.iteration_count.clone(),
                on_input: move |text: String| {
                    if text.chars().count() <= ITERATIONS_MAX_LEN {
                        handlers.iterations.call(text);
                    }
                },
            }
            KeywordSelect {
                label: "Direction",
                id: "anim-direction",
                values: Direction::ALL.iter().map(|k| k.value()).collect::<Vec<_>>(),
                value: config.direction.value(),
                on_change: handlers.direction,
            }
            KeywordSelect {
                label: "Fill Mode",
                id: "anim-fill",
                values: Fill::ALL.iter().map(|k| k.value()).collect::<Vec<_>>(),
                value: config.fill.value(),
                on_change: handlers.fill,
            }
        }
    }
}

/// A select of keywords under its label, which names it.
#[component]
fn KeywordSelect(
    label: &'static str,
    id: &'static str,
    values: Vec<&'static str>,
    value: &'static str,
    on_change: EventHandler<String>,
) -> Element {
    let options = values
        .into_iter()
        .map(|keyword| SelectOption::new(keyword, keyword))
        .collect::<Vec<_>>();
    rsx! {
        div { class: "flex w-full flex-col gap-1",
            label {
                class: "flex min-h-8 shrink-0 items-center pl-2 text-gray-100",
                r#for: id,
                id: "{id}-label",
                "{label}"
            }
            Select {
                id,
                options,
                value: Some(value.to_owned()),
                on_change,
            }
        }
    }
}
