//! The dots behind the tables, which move and scale with the view.

use dioxus::prelude::*;

use super::state::CanvasState;

/// The distance between dots at zoom 1.
const GAP: f64 = 16.0;

#[component]
pub(super) fn Background() -> Element {
    let view = (use_context::<CanvasState>().viewport)();
    let gap = GAP * view.zoom;
    let radius = view.zoom / 2.0;
    rsx! {
        svg { class: "pointer-events-none absolute inset-0 size-full",
            pattern {
                id: "db-diagram-dots",
                x: "{view.x % gap}",
                y: "{view.y % gap}",
                width: "{gap}",
                height: "{gap}",
                pattern_units: "userSpaceOnUse",
                pattern_transform: "translate({-gap / 2.0},{-gap / 2.0})",
                circle {
                    cx: "{radius}",
                    cy: "{radius}",
                    r: "{radius}",
                    fill: "#555",
                }
            }
            rect {
                x: "0",
                y: "0",
                width: "100%",
                height: "100%",
                fill: "url(#db-diagram-dots)",
            }
        }
    }
}
