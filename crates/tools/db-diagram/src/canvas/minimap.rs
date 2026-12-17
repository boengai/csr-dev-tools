//! The map of the whole diagram: a drag on it pans and the wheel zooms.

use dioxus::prelude::*;
use logic_diagram::canvas::minimap_mask;
use logic_diagram::geometry::{
    MINIMAP_HEIGHT, MINIMAP_WIDTH, MiniMap, Rect, Size, js_number, minimap,
};

use super::input::Target;
use super::state::CanvasState;

/// A table's colour, by its place in the diagram.
const PALETTE: [&str; 8] = [
    "oklch(0.55 0.22 310)",
    "oklch(0.65 0.12 260)",
    "oklch(0.6 0.15 240)",
    "oklch(0.65 0.18 165)",
    "oklch(0.75 0.15 85)",
    "oklch(0.6 0.2 15)",
    "oklch(0.7 0.15 30)",
    "oklch(0.6 0.18 200)",
];

/// The tables that have a size.
fn drawn(state: &CanvasState) -> Vec<(usize, Rect)> {
    state
        .rects()
        .into_iter()
        .enumerate()
        .filter(|(_, rect)| rect.width > 0.0)
        .collect()
}

/// What the map shows now.
pub(super) fn view(state: &CanvasState) -> MiniMap {
    let rects: Vec<Rect> = drawn(state).into_iter().map(|(_, rect)| rect).collect();
    let element = Size {
        width: MINIMAP_WIDTH,
        height: MINIMAP_HEIGHT,
    };
    minimap(&rects, *state.viewport.read(), *state.size.read(), element)
}

#[component]
pub(super) fn Map() -> Element {
    let state = use_context::<CanvasState>();
    let map = view(&state);
    let shown = map.view_box;
    let view_box = [shown.x, shown.y, shown.width, shown.height]
        .map(js_number)
        .join(" ");
    rsx! {
        div {
            class: "absolute right-0 bottom-0 z-1001 m-[15px] cursor-pointer overflow-hidden rounded-lg border border-[oklch(0.25_0.008_270)] bg-[oklch(0.12_0.008_270)]",
            onpointerdown: move |event| {
                event.stop_propagation();
                state.press(&event, Target::MiniMap);
            },
            ondoubleclick: move |event| event.stop_propagation(),
            onwheel: move |event| state.wheeled_over_map(&event),
            title: "Mini Map",
            svg {
                class: "block",
                role: "img",
                "aria-label": "Mini Map",
                width: "{MINIMAP_WIDTH}",
                height: "{MINIMAP_HEIGHT}",
                view_box,
                for (index, rect) in drawn(&state) {
                    rect {
                        key: "{index}",
                        x: "{rect.x}",
                        y: "{rect.y}",
                        width: "{rect.width}",
                        height: "{rect.height}",
                        rx: "5",
                        ry: "5",
                        fill: PALETTE[index % PALETTE.len()],
                        stroke: "oklch(0.25 0.008 270)",
                        stroke_width: "2",
                        shape_rendering: "crispEdges",
                    }
                }
                path {
                    class: "pointer-events-none",
                    d: minimap_mask(&map),
                    fill: "rgba(0, 0, 0, 0.6)",
                    fill_rule: "evenodd",
                    stroke: "oklch(0.55 0.22 310)",
                    stroke_width: "{2.0 * map.view_scale}",
                }
            }
        }
    }
}
