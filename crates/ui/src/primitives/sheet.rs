#![doc = include_str!("sheet.md")]

use dioxus::prelude::*;

use crate::components::icons::XIcon;
use crate::primitives::modal_frame::{ModalFrame, Shape, use_modal_close};

const TITLE_ID: &str = "nav-sheet-title";

/// A modal drawer from the left edge that holds a navigation landmark. There
/// is one on a page. The owner holds `open`: it sets it to `false` when
/// `on_close_request` asks.
///
/// ```no_run
/// # use dioxus::prelude::*;
/// # use ui::primitives::sheet::NavSheet;
/// fn sidebar() -> Element {
///     rsx! {
///         NavSheet { open: true, label: "Tool navigation", on_close_request: move |()| {} }
///     }
/// }
/// ```
///
/// Like every common component, it takes no class (ADR-0034 §5):
///
/// ```compile_fail
/// # use dioxus::prelude::*;
/// # use ui::primitives::sheet::NavSheet;
/// fn sidebar() -> Element {
///     rsx! {
///         NavSheet { open: true, label: "Tool navigation", on_close_request: move |()| {}, class: "unstyled" }
///     }
/// }
/// ```
#[component]
pub fn NavSheet(
    open: bool,
    /// The name of the drawer and of the `nav` in it.
    label: String,
    on_close_request: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        ModalFrame {
            open,
            shape: Shape::Sheet,
            labelled_by: TITLE_ID,
            on_close_request,
            on_after_close: move |()| {},
            nav {
                class: "flex min-h-0 grow flex-col pt-(--safe-area-inset-top) pb-(--safe-area-inset-bottom) pl-[env(safe-area-inset-left)] max-tablet:pr-[env(safe-area-inset-right)]",
                "aria-label": label.clone(),
                h2 { id: TITLE_ID, class: "sr-only", "{label}" }
                div { class: "flex grow flex-col overflow-y-auto pb-4",
                    CloseRow {}
                    {children}
                }
            }
        }
    }
}

#[component]
fn CloseRow() -> Element {
    let close = use_modal_close();
    rsx! {
        div { class: "flex items-center justify-end px-2 pt-2",
            button {
                class: "flex size-10 items-center justify-center rounded text-gray-400 transition-colors hover:text-white",
                r#type: "button",
                "aria-label": "Close navigation",
                onclick: move |_| close.call(()),
                XIcon { size: 20 }
            }
        }
    }
}

#[cfg(test)]
mod tests;
