//! The navigation drawer, `main`'s `Sidebar.tsx`: home, then every Tool under
//! its category.

use dioxus::prelude::*;
use registry::{CATEGORY_ORDER, TOOLS};

use crate::primitives::sheet::NavSheet;

/// The router sets `aria-current` on the link to the page that shows.
const ITEM: &str = "flex w-full cursor-pointer items-center gap-2 rounded-l border-r-2 border-r-transparent py-2 pl-3 text-gray-300 transition-colors hover:bg-primary/10 hover:text-white aria-[current=page]:border-r-primary aria-[current=page]:bg-primary/[0.08] aria-[current=page]:text-primary-light";

#[component]
pub(super) fn Sidebar(open: bool, on_close: EventHandler<()>) -> Element {
    rsx! {
        NavSheet { open, label: "Tool navigation", on_close_request: on_close,
            div { class: "mb-2 px-1",
                // The router calls this on a plain click only: one that opens
                // a new tab or window leaves the drawer open.
                Link {
                    class: ITEM,
                    to: "/",
                    onclick: move |_| on_close.call(()),
                    span { class: "shrink-0", "aria-hidden": "true", "🏠" }
                    span { class: "truncate", "Home" }
                }
            }
            for category in CATEGORY_ORDER {
                div { key: "{category.as_str()}", class: "flex flex-col",
                    span { class: "px-3 pt-4 pb-1 text-[0.6rem] tracking-[0.12em] text-gray-500 uppercase",
                        "{category.as_str()}"
                    }
                    ul { class: "flex flex-col",
                        for tool in TOOLS.iter().filter(|tool| tool.category == category) {
                            li { key: "{tool.key.as_str()}",
                                Link {
                                    class: ITEM,
                                    to: "/tools/{tool.key.as_str()}",
                                    title: tool.name,
                                    onclick: move |_| on_close.call(()),
                                    span { class: "shrink-0", "{tool.emoji}" }
                                    span { class: "truncate", "{tool.name}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
