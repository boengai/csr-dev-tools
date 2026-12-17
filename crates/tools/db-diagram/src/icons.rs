//! The two icons `main`'s Tool draws that `ui` keeps to itself.

use dioxus::prelude::*;

/// `main`'s `XIcon`.
#[component]
pub(crate) fn CrossIcon(size: u32) -> Element {
    rsx! {
        Icon { size,
            path { d: "M18 6 6 18" }
            path { d: "m6 6 12 12" }
        }
    }
}

/// `main`'s `ListIcon`.
#[component]
pub(crate) fn ListIcon() -> Element {
    rsx! {
        Icon { size: 16,
            path { d: "M3 12h.01" }
            path { d: "M3 18h.01" }
            path { d: "M3 6h.01" }
            path { d: "M8 12h13" }
            path { d: "M8 18h13" }
            path { d: "M8 6h13" }
        }
    }
}

#[component]
fn Icon(size: u32, children: Element) -> Element {
    rsx! {
        svg {
            "aria-hidden": "true",
            fill: "none",
            height: "{size}",
            stroke: "currentColor",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            stroke_width: "2",
            view_box: "0 0 24 24",
            width: "{size}",
            {children}
        }
    }
}
