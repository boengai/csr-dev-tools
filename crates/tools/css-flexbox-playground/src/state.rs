//! The Tool's state: what it holds, and the page drawn for it.

use dioxus::prelude::*;
use logic_css_flexbox::{Align, Direction, Field, Flexbox, Justify, Wrap};

use crate::view::{Handlers, Screen};

/// The state of the Tool, which lives as long as the body is shown: the container,
/// its items and the one selected.
#[component]
pub(crate) fn Playground() -> Element {
    let flexbox = use_signal(Flexbox::default);
    rsx! {
        Screen { flexbox: flexbox(), handlers: handlers(flexbox) }
    }
}

/// What each thing the visitor does does to the state.
pub(crate) fn handlers(mut flexbox: Signal<Flexbox>) -> Handlers {
    Handlers {
        direction: EventHandler::new(move |value: String| {
            if let Some(direction) = Direction::from_value(&value) {
                flexbox.write().direction = direction;
            }
        }),
        justify: EventHandler::new(move |value: String| {
            if let Some(justify) = Justify::from_value(&value) {
                flexbox.write().justify_content = justify;
            }
        }),
        align: EventHandler::new(move |value: String| {
            if let Some(align) = Align::from_value(&value) {
                flexbox.write().align_items = align;
            }
        }),
        wrap: EventHandler::new(move |value: String| {
            if let Some(wrap) = Wrap::from_value(&value) {
                flexbox.write().wrap = wrap;
            }
        }),
        gap: EventHandler::new(move |text: String| flexbox.write().set_gap(&text)),
        add: EventHandler::new(move |()| flexbox.write().add_item()),
        remove: EventHandler::new(move |()| flexbox.write().remove_item()),
        toggle: EventHandler::new(move |index: usize| flexbox.write().toggle(index)),
        item: EventHandler::new(move |(index, field, text): (usize, Field, String)| {
            flexbox.write().set_item(index, field, &text);
        }),
    }
}

#[cfg(test)]
mod tests;
