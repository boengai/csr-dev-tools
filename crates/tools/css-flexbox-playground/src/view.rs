//! What the Tool draws, in the order `main` lays it out: the controls, a rule,
//! the preview and the CSS. The preview's container and item styles are set as
//! style properties (ADR-0034 §11), which the browser parses as CSS values and
//! ignores when they are not one; no text is ever made part of a style string.

use dioxus::prelude::*;
use logic_css_flexbox::{Field, Flexbox};
use logic_css_grid::item_color;
use ui::components::css_output_cell::CssOutputCell;

use crate::controls::Controls;

/// What the visitor does, told to the owner, who gives back a new state. The
/// selects and the gap say their text; an item is named by its place.
#[derive(Clone, PartialEq)]
pub(crate) struct Handlers {
    pub(crate) direction: EventHandler<String>,
    pub(crate) justify: EventHandler<String>,
    pub(crate) align: EventHandler<String>,
    pub(crate) wrap: EventHandler<String>,
    pub(crate) gap: EventHandler<String>,
    pub(crate) add: EventHandler<()>,
    pub(crate) remove: EventHandler<()>,
    pub(crate) toggle: EventHandler<usize>,
    pub(crate) item: EventHandler<(usize, Field, String)>,
}

/// The whole Tool for a state.
#[component]
pub(crate) fn Screen(flexbox: Flexbox, handlers: Handlers) -> Element {
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            Controls { flexbox: flexbox.clone(), handlers: handlers.clone() }
            div { class: "border-t-2 border-dashed border-gray-900" }
            Preview { flexbox: flexbox.clone(), on_toggle: handlers.toggle }
            CssOutputCell { copy_label: "CSS flexbox", value: flexbox.css() }
        }
    }
}

/// The container with its items, each a button that selects it. Each style is
/// a property of its own.
#[component]
fn Preview(flexbox: Flexbox, on_toggle: EventHandler<usize>) -> Element {
    rsx! {
        div {
            class: "min-h-48 rounded-lg border border-gray-800 p-4",
            display: "flex",
            align_items: flexbox.align_items.value(),
            flex_direction: flexbox.direction.value(),
            flex_wrap: flexbox.wrap.value(),
            gap: flexbox.gap_css(),
            justify_content: flexbox.justify_content.value(),
            for (index, item) in flexbox.items().iter().enumerate() {
                button {
                    key: "{index}",
                    class: "text-sm flex h-16 w-16 items-center justify-center rounded font-bold text-white data-[state=active]:ring-2 data-[state=active]:ring-white",
                    r#type: "button",
                    "aria-label": "Item {index + 1}",
                    "aria-pressed": "{flexbox.is_selected(index)}",
                    "data-state": if flexbox.is_selected(index) { "active" } else { "inactive" },
                    background_color: item_color(index),
                    flex_grow: item.text(Field::Grow),
                    flex_shrink: item.text(Field::Shrink),
                    order: item.text(Field::Order),
                    onclick: move |_| on_toggle.call(index),
                    "{index + 1}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
