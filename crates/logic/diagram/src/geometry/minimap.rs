//! The `MiniMap`'s view box: what part of the flow its `svg` shows, so that every
//! node and the viewport are in it (the selector and `MiniMapComponent`).

use super::fit::{bounds_of_rects, nodes_bounds};
use super::number::max;
use super::types::{Rect, Size, Viewport};

/// The size of the `MiniMap`'s `svg`, when its style gives none.
pub const MINIMAP_WIDTH: f64 = 200.0;
pub const MINIMAP_HEIGHT: f64 = 150.0;
/// `offsetScale`: the margin around, in `svg` pixels.
pub const MINIMAP_OFFSET_SCALE: f64 = 5.0;

/// What the `MiniMap` shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiniMap {
    /// The part of the flow the pane shows (`viewBB`): the mask's hole.
    pub view: Rect,
    /// The nodes and the view together (`boundingRect`).
    pub bounds: Rect,
    /// Flow units to one pixel of the `svg`: how far a drag of the `MiniMap` moves.
    pub view_scale: f64,
    /// The `svg`'s `viewBox`.
    pub view_box: Rect,
}

/// The `MiniMap` of `nodes` (their rectangles in the flow) for a pane of `pane`
/// at `viewport`, in an `svg` of `element`.
#[must_use]
pub fn minimap(nodes: &[Rect], viewport: Viewport, pane: Size, element: Size) -> MiniMap {
    let view = Rect {
        x: -viewport.x / viewport.zoom,
        y: -viewport.y / viewport.zoom,
        width: pane.width / viewport.zoom,
        height: pane.height / viewport.zoom,
    };
    let bounds = if nodes.is_empty() {
        view
    } else {
        bounds_of_rects(nodes_bounds(nodes), view)
    };
    let view_scale = max(bounds.width / element.width, bounds.height / element.height);
    let (view_width, view_height) = (view_scale * element.width, view_scale * element.height);
    let offset = MINIMAP_OFFSET_SCALE * view_scale;
    MiniMap {
        view,
        bounds,
        view_scale,
        view_box: Rect {
            x: bounds.x - (view_width - bounds.width) / 2.0 - offset,
            y: bounds.y - (view_height - bounds.height) / 2.0 - offset,
            width: view_width + offset * 2.0,
            height: view_height + offset * 2.0,
        },
    }
}
