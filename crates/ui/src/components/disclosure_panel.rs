//! [`DisclosurePanel`], `main`'s `DisclosurePanel.tsx` with `padding="none"`,
//! the one padding a Tool asks for: a labelled button that shows and hides what
//! is under it. It opens and closes by `grid-template-rows` (ADR-0034 §6), and
//! removes its contents once they have closed.

use std::sync::atomic::Ordering;
use std::time::Duration;

use dioxus::prelude::*;
use platform::timers::Timeout;

use super::text_field::NEXT_ID;

/// How long the closing runs, as the classes below have it.
const CLOSING: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    Closed,
    Open,
    /// Still drawn, while it closes.
    Closing,
}

impl Panel {
    /// What a press of the button makes of it.
    fn pressed(self) -> Self {
        match self {
            Self::Open => Self::Closing,
            Self::Closed | Self::Closing => Self::Open,
        }
    }
}

/// A button named `label` over `children`, which show while it is open. It
/// starts closed.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::components::disclosure_panel::DisclosurePanel;
/// fn help() -> Element {
///     rsx! {
///         DisclosurePanel { label: "Shortcuts", p { "Ctrl+F finds." } }
///     }
/// }
/// ```
#[component]
pub fn DisclosurePanel(label: &'static str, children: Element) -> Element {
    let id = use_hook(|| format!("disclosure-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let mut panel = use_signal(|| Panel::Closed);
    // Replaced by the next press, which cancels a removal still waiting.
    let mut removal = use_signal(|| None::<Timeout>);
    let remove = use_callback(move |()| panel.set(Panel::Closed));
    let press = move |_| {
        let next = panel.peek().pressed();
        panel.set(next);
        removal.set(None);
        if next == Panel::Closing {
            match Timeout::start(CLOSING, move || remove.call(())) {
                Ok(timeout) => removal.set(Some(timeout)),
                // No timers off the browser, so it is removed at once.
                Err(_) => remove.call(()),
            }
        }
    };
    let state = panel();
    let closing = (state == Panel::Closing).then_some("");
    rsx! {
        div { class: "flex flex-col gap-2",
            button {
                class: "relative flex cursor-pointer items-center gap-2 text-body-xs text-gray-400 before:absolute before:inset-x-0 before:inset-y-[-8px] before:content-[''] hover:text-gray-200 focus-visible:ring-2 focus-visible:ring-primary focus-visible:outline-none",
                r#type: "button",
                "aria-controls": "{id}",
                "aria-expanded": if state == Panel::Open { "true" } else { "false" },
                onclick: press,
                span {
                    class: "inline-block transition-transform",
                    class: if state == Panel::Open { "rotate-90" },
                    "▶"
                }
                "{label}"
            }
            div { id: "{id}",
                if state != Panel::Closed {
                    div {
                        class: "grid grid-rows-[1fr] transition-[grid-template-rows,opacity] duration-200 starting:grid-rows-[0fr] starting:opacity-0 data-closing:grid-rows-[0fr] data-closing:opacity-0",
                        "data-closing": closing,
                        "inert": closing,
                        div { class: "overflow-hidden",
                            div { class: "rounded border border-gray-800 bg-gray-950",
                                {children}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
