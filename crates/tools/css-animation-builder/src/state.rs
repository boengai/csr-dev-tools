//! The Tool's state: what it holds, and the page drawn for it.

use dioxus::prelude::*;
use logic_css_animation::{Animation, Direction, Field, Fill, Timing};

use crate::view::{Handlers, Screen};

/// The state of the Tool, which lives as long as the body is shown: the
/// animation, its keyframes, and whether the preview is playing.
#[component]
pub(crate) fn Builder() -> Element {
    let animation = use_signal(Animation::default);
    rsx! {
        Screen { animation: animation(), handlers: handlers(animation) }
    }
}

/// What each thing the visitor does does to the state.
pub(crate) fn handlers(mut animation: Signal<Animation>) -> Handlers {
    Handlers {
        duration: EventHandler::new(move |text: String| animation.write().set_duration(&text)),
        timing: EventHandler::new(move |value: String| {
            if let Some(timing) = Timing::from_value(&value) {
                animation.write().set_timing(timing);
            }
        }),
        iterations: EventHandler::new(move |text: String| {
            animation.write().set_iteration_count(&text);
        }),
        direction: EventHandler::new(move |value: String| {
            if let Some(direction) = Direction::from_value(&value) {
                animation.write().set_direction(direction);
            }
        }),
        fill: EventHandler::new(move |value: String| {
            if let Some(fill) = Fill::from_value(&value) {
                animation.write().set_fill(fill);
            }
        }),
        step: EventHandler::new(move |(index, field, text): (usize, Field, String)| {
            animation.write().set_step(index, field, &text);
        }),
        color: EventHandler::new(move |(index, color): (usize, String)| {
            animation.write().set_color(index, &color);
        }),
        add: EventHandler::new(move |percent: u8| animation.write().add_step(percent)),
        remove: EventHandler::new(move |index: usize| animation.write().remove_step(index)),
        pause: EventHandler::new(move |()| animation.write().toggle_playing()),
        restart: EventHandler::new(move |()| animation.write().restart()),
    }
}

#[cfg(test)]
mod tests;
