//! The menu's open list: a page-sized layer in the top layer, the menu on it,
//! and a row for each item.

use std::rc::Rc;

use dioxus::events::MountedEvent;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use platform::ElementRef;
use platform::Error;
use platform::events::on_window_blur;
use platform::scroll_lock::ScrollLock;

use super::MenuItem;
use super::state::State;

/// A layer over the whole page: a press on it is a press outside the menu, and
/// goes no further. The menu sits on it.
#[component]
pub(super) fn Layer(list_id: String, trigger_id: String) -> Element {
    let mut state = use_context::<State>();
    let data_side = state.popup.data_side();
    rsx! {
        Held {}
        div {
            popover: "manual",
            class: "fixed inset-0 m-0 h-full max-h-none w-full max-w-none overflow-visible border-0 bg-transparent p-0",
            onmounted: move |event: MountedEvent| {
                state.popup.layer.set(ElementRef::from_mounted(&event).ok());
            },
            // The press must not move focus: it goes back to the trigger.
            onmousedown: move |event| {
                event.prevent_default();
                state.close();
            },
            onkeydown: move |event| state.on_key(&event),
            div {
                id: list_id,
                role: "menu",
                tabindex: "-1",
                // Under the trigger, 4 px below it, and centred on it: the
                // list is placed on the trigger's left edge, as wide as the
                // trigger, and the shift centres it. `data-side` says which
                // way the 4 px go.
                class: "fixed z-50 min-w-[160px] translate-x-[calc((var(--trigger-width)-100%)/2)] rounded-md border border-gray-800 bg-gray-900 py-1 shadow-lg outline-none data-[side=bottom]:mt-1 data-[side=top]:-mt-1",
                "aria-orientation": "vertical",
                "aria-labelledby": trigger_id,
                "data-side": data_side,
                onmounted: move |event: MountedEvent| {
                    state.popup.list.set(ElementRef::from_mounted(&event).ok());
                    state.list_mounted.set(Some(event.data()));
                },
                // Focus on the menu itself (a press on its padding) leaves no
                // row highlighted. A row's own focus does not reach here.
                onfocus: move |_| state.menu_focused(),
                onmousedown: move |event| event.stop_propagation(),
                for (index, item) in state.items.read().iter().enumerate() {
                    ItemRow {
                        // A row is its place in the items it opened with.
                        key: "{index}",
                        index,
                        item: item.clone(),
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn ItemRow(index: usize, item: MenuItem) -> Element {
    let state = use_context::<State>();
    let highlighted = (state.highlighted)() == Some(index);
    rsx! {
        div {
            role: "menuitem",
            tabindex: "-1",
            class: "cursor-pointer px-3 py-1.5 text-body-sm transition-colors outline-none hover:bg-gray-800 focus:bg-gray-800 data-[state=active]:text-primary data-[state=inactive]:text-gray-300",
            "data-state": if item.active { "active" } else { "inactive" },
            "data-highlighted": highlighted.then_some(""),
            "data-testid": item.test_id.clone(),
            onmounted: move |event: MountedEvent| state.row_mounted(index, event.data()),
            // A press on a row focuses it, with or without a hover first.
            onfocus: move |_| state.hover(index),
            onmouseenter: move |_| state.hover(index),
            onmouseleave: move |_| state.unhover(index),
            onclick: move |_| state.select(index),
            "{item.label}"
        }
    }
}

/// What holds while the menu is open, and is let go with it: the page's
/// scroll lock, and a listener for the window losing focus, which closes it
/// as it does in Radix. Dropped with the layer, so a menu unmounted while
/// open leaves nothing behind.
#[component]
fn Held() -> Element {
    let state = use_context::<State>();
    let blurred = use_callback(move |()| state.close());
    use_hook(move || {
        Rc::new((
            logged(ScrollLock::acquire()),
            logged(on_window_blur(move || blurred.call(()))),
        ))
    });
    rsx! {}
}

/// For a step the menu can go on without: a failure is logged.
fn logged<T>(result: Result<T, Error>) -> Option<T> {
    result
        .inspect_err(|error| warn!("a menu cannot hold the page: {error}"))
        .ok()
}
