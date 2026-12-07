//! The `MiniMap`'s mask and its drag (`XYMinimap`).

use crate::geometry::{MINIMAP_OFFSET_SCALE, MiniMap, Viewport, js_number};

/// The view after a drag of `x`, `y` screen pixels on a `MiniMap` of
/// `view_scale`: the view goes the other way from the pointer.
#[must_use]
pub fn minimap_drag(viewport: Viewport, x: f64, y: f64, view_scale: f64) -> Viewport {
    let scale = view_scale * viewport.zoom.max(viewport.zoom.ln());
    Viewport {
        x: viewport.x - x * scale,
        y: viewport.y - y * scale,
        zoom: viewport.zoom,
    }
}

/// The path that dims all but what the pane shows: an outer rectangle past the
/// view box, and the view, cut out by `evenodd`.
#[must_use]
pub fn minimap_mask(map: &MiniMap) -> String {
    let (outer, view) = (map.view_box, map.view);
    let offset = MINIMAP_OFFSET_SCALE * map.view_scale;
    let n = js_number;
    format!(
        "M{},{}h{}v{}h{}z M{},{}h{}v{}h{}z",
        n(outer.x - offset),
        n(outer.y - offset),
        n(outer.width + offset * 2.0),
        n(outer.height + offset * 2.0),
        n(-outer.width - offset * 2.0),
        n(view.x),
        n(view.y),
        n(view.width),
        n(view.height),
        n(-view.width)
    )
}
