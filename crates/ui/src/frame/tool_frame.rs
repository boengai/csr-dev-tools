//! [`ToolFrame`], the frame every Tool renders in (ADR-0035 §9). On the
//! dashboard it is a tile whose triggers open the Tool in a [`Dialog`]. On the
//! Tool's own page it is the Tool inline, with no tile and no dialog.

use dioxus::prelude::*;

use crate::components::button::Button;
use crate::frame::presentation::{DialogPresentation, ToolPresentation, use_tool_presentation};
use crate::primitives::dialog::Dialog;
/// Re-exported for Tools: the `gates` crate bans the path to the primitive
/// in a Tool crate, since a Tool builds no dialog of its own.
pub use crate::primitives::dialog::DialogSize;

/// A trigger's key: its place, written out. Formatting a number for it would
/// add code to the module of every Tool, and each has a byte ceiling. No Tool
/// has more triggers than this.
const PLACES: [&str; 4] = ["0", "1", "2", "3"];

#[component]
pub fn ToolFrame(
    title: String,
    description: Option<String>,
    #[props(default = DialogSize::Screen)] size: DialogSize,
    /// The labels of the tile's buttons, each of which opens the dialog.
    triggers: Vec<&'static str>,
    /// Told which trigger was pressed, by its place in `triggers`, before the
    /// dialog's body renders.
    on_trigger: Option<EventHandler<usize>>,
    /// Clears the Tool's input. On the dashboard it runs once the user has
    /// closed the dialog. On the page, the page runs it.
    on_reset: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    match use_tool_presentation() {
        ToolPresentation::Page { register_reset } => rsx! {
            Surface {
                title,
                description,
                register_reset,
                on_reset,
                {children}
            }
        },
        ToolPresentation::Dialog => rsx! {
            Tile {
                title,
                description,
                size,
                triggers,
                on_trigger,
                on_reset,
                {children}
            }
        },
    }
}

#[component]
fn Surface(
    title: String,
    description: Option<String>,
    register_reset: Callback<Option<EventHandler<()>>>,
    on_reset: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    use_effect(use_reactive!(|on_reset| register_reset.call(on_reset)));
    use_drop(move || register_reset.call(None));
    rsx! {
        section {
            class: "flex w-full grow flex-col gap-4",
            "aria-label": title,
            "data-slot": "tool-surface",
            Description { text: description }
            DialogPresentation { {children} }
        }
    }
}

#[component]
fn Tile(
    title: String,
    description: Option<String>,
    size: DialogSize,
    triggers: Vec<&'static str>,
    on_trigger: Option<EventHandler<usize>>,
    on_reset: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    let mut open = use_signal(|| false);
    let press = use_callback(move |index: usize| {
        if let Some(on_trigger) = on_trigger {
            on_trigger.call(index);
        }
        open.set(true);
    });
    #[cfg(test)]
    if let Some(browser) = try_consume_context::<crate::primitives::stand_in::StandInBrowser>() {
        browser.render_tile(press);
    }
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            Description { text: description }
            div { class: "flex grow flex-col items-center justify-center gap-2",
                for (index, label) in triggers.into_iter().enumerate() {
                    // By place, not label: a Tool that renames its trigger (the
                    // Codec's open mode) keeps the button the dialog returns
                    // focus to.
                    Button {
                        key: "{PLACES.get(index).copied().unwrap_or_default()}",
                        block: true,
                        on_click: move |()| press.call(index),
                        "{label}"
                    }
                }
            }
        }
        Dialog {
            open: open(),
            title,
            size,
            on_close_request: move |()| open.set(false),
            on_after_close: move |()| {
                if let Some(on_reset) = on_reset {
                    on_reset.call(());
                }
            },
            {children}
        }
    }
}

#[component]
fn Description(text: Option<String>) -> Element {
    rsx! {
        if let Some(text) = text {
            p { class: "shrink-0 text-body-xs text-gray-400", "{text}" }
        }
    }
}

#[cfg(test)]
mod tests;
