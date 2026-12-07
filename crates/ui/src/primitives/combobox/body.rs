//! The search field, the list it filters and the footer that names the keys.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::scroll::into_view_nearest;

use super::PaletteItem;
use super::search::{self, Keyed};
use crate::components::icons::SearchIcon;
use crate::mod_key::on_apple;
use crate::primitives::modal_frame::use_modal_close;

const LIST_ID: &str = "command-palette-results";
const NOTHING_FOUND: &str = "No tools found";

fn option_id(item: &str) -> String {
    format!("command-palette-option-{item}")
}

#[component]
pub(super) fn Body(
    open: bool,
    items: Vec<PaletteItem>,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let mut query = use_signal(String::new);
    let mut highlight = use_signal(|| 0_usize);
    let close = use_modal_close();
    let found = search::found(&items, &query.read());
    let len = found.len();
    let shown = search::within(highlight(), len);
    let active = found.get(shown).map(|item| item.id);
    // `open` is as of the last draw, so one pick is also all each draw takes: a
    // key and a click can both arrive before the owner's close is drawn.
    let picked = use_hook(|| Rc::new(Cell::new(false)));
    picked.set(false);
    let pick = use_callback(move |item: &'static str| {
        // A palette on its way out takes no more picks.
        if open && !picked.replace(true) {
            close.call(());
            on_pick.call(item);
        }
    });
    let key = {
        let items = items.clone();
        move |event: KeyboardEvent| {
            // Read now, not at the last draw: a browser can hand over this key
            // before the one before it has been drawn.
            let found = search::found(&items, &query.peek());
            let at = search::within(*highlight.peek(), found.len());
            let step = search::keyed(&event.key(), event.is_auto_repeating(), at, found.len());
            if step != Keyed::Nothing {
                event.prevent_default();
            }
            match step {
                Keyed::Nothing | Keyed::Hold => {}
                Keyed::Move(to) => highlight.set(to),
                Keyed::Pick => {
                    if let Some(item) = found.get(at) {
                        pick.call(item.id);
                    }
                }
            }
        }
    };
    rsx! {
        Field {
            query,
            expanded: len > 0,
            active: active.map(option_id),
            on_input: move |typed| {
                query.set(typed);
                highlight.set(0);
            },
            on_key: key,
        }
        ul {
            class: "max-h-72 overflow-y-auto p-2",
            id: LIST_ID,
            role: "listbox",
            "aria-label": "Search results",
            for (index, item) in found.iter().copied().enumerate() {
                Row {
                    key: "{item.id}",
                    item: *item,
                    index,
                    selected: index == shown,
                    on_hover: move |at| highlight.set(at),
                    on_pick: pick,
                }
            }
        }
        if len == 0 {
            p { class: "px-3 py-6 text-center text-gray-500", "{NOTHING_FOUND}" }
        }
        Footer {}
    }
}

#[component]
fn Field(
    query: ReadSignal<String>,
    expanded: bool,
    active: Option<String>,
    on_input: EventHandler<String>,
    on_key: EventHandler<KeyboardEvent>,
) -> Element {
    let shortcut = use_hook(|| if on_apple() { "⌘K" } else { "Ctrl+K" });
    rsx! {
        div { class: "flex items-center gap-3 border-b border-gray-800 px-4 py-3",
            SearchIcon { size: 18 }
            input {
                class: "grow bg-transparent text-white placeholder:text-gray-500 focus:outline-none",
                r#type: "text",
                role: "combobox",
                // `showModal()` sends focus here.
                autofocus: true,
                autocomplete: "off",
                spellcheck: "false",
                placeholder: "Search tools...",
                value: "{query}",
                "aria-activedescendant": active,
                "aria-autocomplete": "list",
                "aria-controls": LIST_ID,
                "aria-expanded": "{expanded}",
                "aria-label": "Search tools",
                oninput: move |event| on_input.call(event.value()),
                onkeydown: move |event| on_key.call(event),
            }
            kbd { class: "hidden rounded bg-gray-800 px-1.5 py-0.5 text-body-xs text-gray-500 tablet:inline-block",
                "{shortcut}"
            }
        }
    }
}

#[component]
fn Row(
    item: PaletteItem,
    index: usize,
    selected: bool,
    on_hover: EventHandler<usize>,
    on_pick: Callback<&'static str>,
) -> Element {
    let mut element = use_signal(|| None::<ElementRef>);
    // When the highlight comes to this row, and when the row mounts under it.
    // `index` is read so a highlighted row that moves up the list is followed.
    use_effect(use_reactive!(|(selected, index)| {
        if selected
            && let Some(element) = element.read().as_ref()
            && let Err(error) = into_view_nearest(element)
        {
            warn!("the palette's option {index} cannot be scrolled to: {error}");
        }
    }));
    rsx! {
        li {
            class: "flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2",
            class: if selected { "bg-primary/20 text-white" } else { "text-gray-300 hover:bg-gray-900" },
            id: option_id(item.id),
            role: "option",
            "aria-selected": "{selected}",
            onmounted: move |event| element.set(ElementRef::from_mounted(&event).ok()),
            onmouseenter: move |_| on_hover.call(index),
            onclick: move |_| on_pick.call(item.id),
            span { class: "text-lg", "{item.emoji}" }
            span { class: "grow truncate", "{item.name}" }
            span { class: "rounded bg-gray-800 px-2 py-0.5 text-body-xs text-gray-400",
                "{item.category}"
            }
        }
    }
}

#[component]
fn Footer() -> Element {
    rsx! {
        div { class: "flex items-center gap-4 border-t border-gray-800 px-4 py-2 text-body-xs text-gray-500",
            for (key, does) in [("↑↓", " navigate"), ("↵", " select"), ("esc", " close")] {
                span { key: "{key}",
                    kbd { class: "rounded bg-gray-800 px-1.5 py-0.5 text-gray-400",
                        "{key}"
                    }
                    "{does}"
                }
            }
        }
    }
}
