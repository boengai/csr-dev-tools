//! Zoom in, zoom out and fit view, in the canvas's corner.

use dioxus::prelude::*;
use logic_diagram::geometry::FIT_PADDING;

use super::state::CanvasState;

const PLUS: &str = "M32 18.133H18.133V32h-4.266V18.133H0v-4.266h13.867V0h4.266v13.867H32z";
const MINUS: &str = "M0 0h32v4.2H0z";
const FIT: &str = "M3.692 4.63c0-.53.4-.938.939-.938h5.215V0H4.708C2.13 0 0 2.054 0 4.63v5.216h3.692V4.631zM27.354 0h-5.2v3.692h5.17c.53 0 .984.4.984.939v5.215H32V4.631A4.624 4.624 0 0027.354 0zm.954 24.83c0 .532-.4.94-.939.94h-5.215v3.768h5.215c2.577 0 4.631-2.13 4.631-4.707v-5.139h-3.692v5.139zm-23.677.94c-.531 0-.939-.4-.939-.94v-5.138H0v5.139c0 2.577 2.13 4.707 4.708 4.707h5.138V25.77H4.631z";

#[component]
pub(super) fn Controls() -> Element {
    let state = use_context::<CanvasState>();
    let mut viewport = state.viewport;
    let view = viewport();
    rsx! {
        div {
            class: "absolute bottom-0 left-0 z-1001 m-[15px] flex flex-col shadow-[0_0_2px_1px_rgba(0,0,0,0.08)]",
            onpointerdown: move |event| event.stop_propagation(),
            ondoubleclick: move |event| event.stop_propagation(),
            Control {
                name: "Zoom In",
                disabled: view.at_max_zoom(),
                on_click: move |()| viewport.set(view.zoom_in(*state.size.peek())),
                view_box: "0 0 32 32",
                d: PLUS,
            }
            Control {
                name: "Zoom Out",
                disabled: view.at_min_zoom(),
                on_click: move |()| viewport.set(view.zoom_out(*state.size.peek())),
                view_box: "0 0 32 5",
                d: MINUS,
            }
            Control {
                name: "Fit View",
                disabled: false,
                on_click: move |()| state.fit(FIT_PADDING),
                view_box: "0 0 32 30",
                d: FIT,
            }
        }
    }
}

#[component]
fn Control(
    name: &'static str,
    disabled: bool,
    on_click: EventHandler<()>,
    view_box: &'static str,
    d: &'static str,
) -> Element {
    rsx! {
        button {
            class: "flex size-[26px] cursor-pointer items-center justify-center border-b border-[#5b5b5b] bg-[#2b2b2b] p-1 text-[#f8f8f8] hover:bg-[#3e3e3e] disabled:pointer-events-none disabled:opacity-40",
            r#type: "button",
            title: name,
            "aria-label": name,
            disabled,
            onclick: move |_| on_click.call(()),
            svg { class: "max-h-3 w-full max-w-3 fill-current", view_box,
                path { d }
            }
        }
    }
}
