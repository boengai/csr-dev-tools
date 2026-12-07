//! The canvas (ADR-0039): HTML tables and an SVG layer of edges under one
//! transformed element, with the dots behind, the `MiniMap` and the controls.

mod background;
mod columns;
mod controls;
mod edges;
mod input;
mod keys;
mod minimap;
pub(crate) mod node;
mod state;

use dioxus::prelude::*;
use logic_diagram::canvas::{connection_path, handle_edge, side_of};
use logic_diagram::geometry::Size;
use platform::ElementRef;

use background::Background;
use controls::Controls;
use edges::Edge;
use minimap::Map;
use node::NodeFrame;
use state::Pane;
pub(crate) use state::{CanvasState, use_canvas_state};

#[component]
pub(crate) fn Canvas() -> Element {
    let state = use_context::<CanvasState>();
    keys::use_space_key(&state);
    let mut pane = state.pane;
    let mut size = state.size;
    rsx! {
        section {
            class: "relative min-w-0 flex-1 touch-none overflow-hidden bg-[#141414] select-none",
            class: if (state.panning)() { "cursor-grabbing" } else { "cursor-grab" },
            "aria-label": "Diagram canvas",
            onmounted: move |event: MountedEvent| {
                if let Ok(element) = ElementRef::from_mounted(&event) {
                    pane.set(
                        Some(Pane {
                            element,
                            mounted: event.data(),
                        }),
                    );
                    state.locate();
                }
            },
            onresize: move |event: ResizeEvent| {
                if let Ok(measured) = event.get_border_box_size() {
                    size.set(Size {
                        width: measured.width,
                        height: measured.height,
                    });
                    state.locate();
                }
            },
            onpointerenter: move |_| state.locate(),
            onpointerdown: move |event| state.press_pane(&event),
            onpointermove: move |event| state.moved(&event),
            onpointerup: move |event| state.release(&event),
            onpointercancel: move |event| state.release(&event),
            onwheel: move |event| state.wheeled(&event),
            ondoubleclick: move |event| state.double_clicked(&event),
            Background {}
            Plane {
                Edges {}
                ConnectionLine {}
                Nodes {}
            }
            Map {}
            Controls {}
        }
    }
}

/// Everything in the diagram's own units. Only this element's transform
/// changes when the view moves.
#[component]
fn Plane(children: Element) -> Element {
    let state = use_context::<CanvasState>();
    let mut gliding = state.gliding;
    let view = (state.viewport)();
    rsx! {
        div {
            class: "absolute top-0 left-0 origin-top-left",
            class: if gliding() { "transition-transform duration-250" },
            transform: "translate({view.x}px, {view.y}px) scale({view.zoom})",
            ontransitionend: move |_| gliding.set(false),
            {children}
        }
    }
}

#[component]
fn Edges() -> Element {
    let flow = use_context::<CanvasState>().flow;
    rsx! {
        for edge in flow.read().edges.iter() {
            Edge { key: "{edge.id}", edge: edge.clone() }
        }
    }
}

#[component]
fn Nodes() -> Element {
    let flow = use_context::<CanvasState>().flow;
    rsx! {
        for node in flow.read().nodes.iter() {
            NodeFrame { key: "{node.id}", node: node.clone() }
        }
    }
}

/// The line of a connection being dragged.
#[component]
fn ConnectionLine() -> Element {
    let state = use_context::<CanvasState>();
    let Some((from, to)) = (state.line)() else {
        return rsx! {};
    };
    let start = state
        .handles()
        .into_iter()
        .find(|handle| handle.id == from)
        .map(|handle| handle_edge(handle.center, from.kind));
    let Some(start) = start else {
        return rsx! {};
    };
    rsx! {
        svg { class: "pointer-events-none absolute top-0 left-0 z-1001 size-px overflow-visible",
            path {
                d: connection_path(start, side_of(from.kind), to),
                fill: "none",
                stroke: "#b1b1b7",
                stroke_width: "1",
            }
        }
    }
}
