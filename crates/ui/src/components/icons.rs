//! The icons the components draw, `main`'s `src/components/common/icon/`, at
//! 16 px.

use dioxus::prelude::*;

#[component]
pub(crate) fn CopyIcon() -> Element {
    rsx! {
        svg {
            fill: "none",
            height: "16",
            stroke: "currentColor",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            stroke_width: "2",
            view_box: "0 0 24 24",
            width: "16",
            xmlns: "http://www.w3.org/2000/svg",
            rect {
                height: "14",
                rx: "2",
                ry: "2",
                width: "14",
                x: "8",
                y: "8",
            }
            path { d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" }
        }
    }
}

#[component]
pub(crate) fn CheckIcon() -> Element {
    rsx! {
        svg {
            fill: "none",
            height: "16",
            stroke: "currentColor",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            stroke_width: "2",
            view_box: "0 0 24 24",
            width: "16",
            xmlns: "http://www.w3.org/2000/svg",
            path { d: "M20 6 9 17l-5-5" }
        }
    }
}
