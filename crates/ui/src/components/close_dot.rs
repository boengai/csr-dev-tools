use dioxus::prelude::*;

/// The red dot that closes what it sits in. Its X shows on hover and on
/// keyboard focus. The `before` box makes the target larger than the dot.
#[component]
pub(crate) fn CloseDot(on_click: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "group relative size-3 shrink-0 rounded-full bg-error transition-transform duration-150 ease-out outline-none before:absolute before:inset-[-12px] before:content-[''] hover:scale-115 focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 focus-visible:ring-offset-gray-900 active:scale-90",
            r#type: "button",
            // As on `main`, where `motion` adds it. Without it WebKit leaves the
            // dot out of the Tab order.
            tabindex: "0",
            title: "Close",
            "aria-label": "Close dialog",
            onclick: move |_| on_click.call(()),
            span {
                class: "absolute inset-0 flex items-center justify-center text-white opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-visible:opacity-100",
                "aria-hidden": "true",
                svg {
                    fill: "none",
                    height: "10",
                    stroke: "currentColor",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    stroke_width: "2",
                    view_box: "0 0 24 24",
                    width: "10",
                    xmlns: "http://www.w3.org/2000/svg",
                    path { d: "M18 6 6 18" }
                    path { d: "m6 6 12 12" }
                }
            }
        }
    }
}
