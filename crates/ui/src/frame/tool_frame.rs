//! [`ToolFrame`], the frame every Tool renders in (ADR-0035 §9). On the
//! dashboard it is a tile whose triggers open the Tool in a [`Dialog`]. On the
//! Tool's own page it is the Tool inline, with no tile and no dialog.

use dioxus::prelude::*;

use crate::frame::presentation::{DialogPresentation, ToolPresentation, use_tool_presentation};
use crate::primitives::dialog::Dialog;
/// Re-exported for Tools: the `gates` crate bans the path to the primitive
/// in a Tool crate, since a Tool builds no dialog of its own.
pub use crate::primitives::dialog::DialogSize;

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
    rsx! {
        div { class: "flex w-full grow flex-col gap-4",
            Description { text: description }
            div { class: "flex grow flex-col items-center justify-center gap-2",
                for (index, label) in triggers.into_iter().enumerate() {
                    TileTrigger {
                        key: "{label}",
                        label,
                        on_click: move |()| {
                            if let Some(on_trigger) = on_trigger {
                                on_trigger.call(index);
                            }
                            open.set(true);
                        },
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

/// `main`'s block `Button`, as far as a tile needs it. `ui`'s `Button`
/// component replaces it (#301).
#[component]
fn TileTrigger(label: &'static str, on_click: EventHandler<()>) -> Element {
    #[cfg(test)]
    if let Some(browser) = try_consume_context::<crate::primitives::stand_in::StandInBrowser>() {
        browser.render_trigger(on_click);
    }
    rsx! {
        button {
            class: "relative inline-flex min-h-10 w-full shrink-0 items-center justify-center rounded-md border border-primary bg-transparent px-4 py-2 font-medium text-white shadow-[0_4px_6px_-1px_rgb(0_0_0/0.1),0_2px_4px_-1px_rgb(0_0_0/0.06)] transition duration-200 ease-out hover:-translate-y-0.5 hover:bg-primary/90 hover:shadow-[0_10px_15px_-3px_rgb(0_0_0/0.1),0_4px_6px_-2px_rgb(0_0_0/0.05)] focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none active:translate-y-0 active:scale-98 active:duration-100",
            r#type: "button",
            onclick: move |_| on_click.call(()),
            "{label}"
        }
    }
}

#[cfg(test)]
mod tests;
