//! The canvas needs a tablet's width (48rem) or more. A probe that is a pixel
//! wide from there up says which this is, and says again when it changes.

use dioxus::prelude::*;

use crate::workspace::Workspace;

#[component]
pub(crate) fn Gate() -> Element {
    // `None` until the probe is measured.
    let mut wide = use_signal(|| None::<bool>);
    rsx! {
        div {
            class: "pointer-events-none absolute h-px w-0 tablet:w-px",
            "aria-hidden": "true",
            onresize: move |event: ResizeEvent| {
                if let Ok(size) = event.get_border_box_size() {
                    wide.set(Some(size.width > 0.0));
                }
            },
        }
        match wide() {
            Some(true) => rsx! {
                Workspace {}
            },
            Some(false) => rsx! {
                Blocker {}
            },
            None => rsx! {},
        }
    }
}

#[component]
fn Blocker() -> Element {
    rsx! {
        div { class: "flex grow flex-col items-center justify-center gap-3 p-8 text-center",
            p { class: "text-body-sm text-gray-200", "DB Diagram needs a larger screen." }
            p { class: "text-body-xs text-gray-500",
                "The canvas, toolbar, and side panels are designed for tablet-and-up viewports. Please open this tool on a tablet or desktop browser."
            }
        }
    }
}
