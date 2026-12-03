//! The controls above the preview, in the order `main` lays them out: the four
//! selects, the gap, the item count with its two buttons, and, for the item
//! that was clicked, its three sliders.

use dioxus::prelude::*;
use logic_css_flexbox::{
    Align, Direction, Field, Flexbox, GAP_RANGE, ITEMS_RANGE, Item, Justify, Wrap,
};
use ui::primitives::select::{Select, SelectOption};
use ui::primitives::slider::Slider;

use crate::view::Handlers;

/// The controls for a state.
#[component]
pub(crate) fn Controls(flexbox: Flexbox, handlers: Handlers) -> Element {
    let count = flexbox.items().len();
    rsx! {
        div { class: "flex shrink-0 flex-col gap-3",
            div { class: "flex flex-wrap gap-4",
                KeywordSelect {
                    label: "Flex direction",
                    placeholder: "Direction",
                    values: Direction::ALL.iter().map(|k| k.value()).collect::<Vec<_>>(),
                    value: flexbox.direction.value(),
                    on_change: handlers.direction,
                }
                KeywordSelect {
                    label: "Justify content",
                    placeholder: "Justify",
                    values: Justify::ALL.iter().map(|k| k.value()).collect::<Vec<_>>(),
                    value: flexbox.justify_content.value(),
                    on_change: handlers.justify,
                }
                KeywordSelect {
                    label: "Align items",
                    placeholder: "Align",
                    values: Align::ALL.iter().map(|k| k.value()).collect::<Vec<_>>(),
                    value: flexbox.align_items.value(),
                    on_change: handlers.align,
                }
                KeywordSelect {
                    label: "Flex wrap",
                    placeholder: "Wrap",
                    values: Wrap::ALL.iter().map(|k| k.value()).collect::<Vec<_>>(),
                    value: flexbox.wrap.value(),
                    on_change: handlers.wrap,
                }
            }
            Slider {
                label: "Gap",
                min: GAP_RANGE.0,
                max: GAP_RANGE.1,
                value: flexbox.gap_text(),
                on_change: handlers.gap,
            }
            div { class: "flex items-center gap-2",
                span { class: "text-body-sm text-gray-400", "Items: {count}" }
                ChipButton {
                    label: "+",
                    disabled: count >= ITEMS_RANGE.1,
                    on_click: handlers.add,
                }
                ChipButton {
                    label: "\u{2212}",
                    disabled: count <= ITEMS_RANGE.0,
                    on_click: handlers.remove,
                }
            }
            if let Some((index, item)) = flexbox.selected() {
                ItemPanel {
                    key: "{index}",
                    index,
                    item,
                    on_item: handlers.item,
                }
            }
        }
    }
}

/// A select of keywords, named by its label alone, as `main` names them.
#[component]
fn KeywordSelect(
    label: &'static str,
    placeholder: &'static str,
    values: Vec<&'static str>,
    value: &'static str,
    on_change: EventHandler<String>,
) -> Element {
    let options = values
        .into_iter()
        .map(|keyword| SelectOption::new(keyword, keyword))
        .collect::<Vec<_>>();
    rsx! {
        Select {
            aria_label: label,
            placeholder,
            options,
            value: Some(value.to_owned()),
            on_change,
        }
    }
}

/// A small button of the add and remove pair.
#[component]
fn ChipButton(label: &'static str, disabled: bool, on_click: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "text-xs rounded border border-gray-700 px-2 py-0.5 text-gray-400 hover:text-gray-100 disabled:opacity-30",
            r#type: "button",
            disabled,
            onclick: move |_| on_click.call(()),
            "{label}"
        }
    }
}

/// The sliders of the item that was clicked, under its number.
#[component]
fn ItemPanel(index: usize, item: Item, on_item: EventHandler<(usize, Field, String)>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2 rounded border border-gray-800 bg-gray-950 p-3",
            span { class: "text-body-sm font-medium text-gray-300", "Item {index + 1}" }
            for field in Field::ALL {
                Slider {
                    key: "{field.label()}",
                    label: field.label(),
                    min: field.range().0,
                    max: field.range().1,
                    value: item.text(field),
                    on_change: move |text: String| on_item.call((index, field, text)),
                }
            }
        }
    }
}
