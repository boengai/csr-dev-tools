//! Fit view: the viewport that holds the nodes (`fitViewport`,
//! `getViewportForBounds`, `getNodesBounds`).

use super::number::{clamp, equal, min};
use super::types::{Rect, Size, Viewport};
use super::zoom::{MAX_ZOOM, MIN_ZOOM};

/// The padding of the fit on mount (`fitView`) and of the zoom to fit button
/// of React Flow's own controls.
pub const FIT_PADDING: f64 = 0.1;
/// The padding of DB Diagram's own "fit view" button.
pub const TOOLBAR_FIT_PADDING: f64 = 0.2;

/// `getBoundsOfRects`: the smallest rectangle that holds both.
#[must_use]
pub fn bounds_of_rects(a: Rect, b: Rect) -> Rect {
    let (left, top) = (a.x.min(b.x), a.y.min(b.y));
    let (right, bottom) = (
        (a.x + a.width).max(b.x + b.width),
        (a.y + a.height).max(b.y + b.height),
    );
    Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

/// `getInternalNodesBounds`: the smallest rectangle that holds every node, or
/// the zero rectangle at the origin when there is none.
#[must_use]
pub fn nodes_bounds(nodes: &[Rect]) -> Rect {
    let mut rects = nodes.iter().copied();
    let Some(first) = rects.next() else {
        return Rect::default();
    };
    rects.fold(bounds_of_rects(first, first), bounds_of_rects)
}

/// A padding as a number of pixels (`parsePadding` of a number): the padding
/// is the share of the pane the bounds are scaled down by.
fn pixels(padding: f64, viewport: f64) -> f64 {
    ((viewport - viewport / (1.0 + padding)) * 0.5).floor()
}

/// `getViewportForBounds` for a padding that is a number, with the zoom kept
/// inside `MIN_ZOOM..=MAX_ZOOM`: the viewport that centres `bounds` in `pane`.
#[must_use]
pub fn viewport_for_bounds(bounds: Rect, pane: Size, padding: f64) -> Viewport {
    let (pad_x, pad_y) = (pixels(padding, pane.width), pixels(padding, pane.height));
    let zoom = min(
        (pane.width - pad_x * 2.0) / bounds.width,
        (pane.height - pad_y * 2.0) / bounds.height,
    );
    let zoom = clamp(zoom, MIN_ZOOM, MAX_ZOOM);
    let x = pane.width / 2.0 - (bounds.x + bounds.width / 2.0) * zoom;
    let y = pane.height / 2.0 - (bounds.y + bounds.height / 2.0) * zoom;
    // The padding the viewport leaves, and the shift where it is less than asked.
    let left = (bounds.x * zoom + x).floor();
    let top = (bounds.y * zoom + y).floor();
    let right = (pane.width - ((bounds.x + bounds.width) * zoom + x)).floor();
    let bottom = (pane.height - ((bounds.y + bounds.height) * zoom + y)).floor();
    let (shift_left, shift_top) = ((left - pad_x).min(0.0), (top - pad_y).min(0.0));
    let (shift_right, shift_bottom) = ((right - pad_x).min(0.0), (bottom - pad_y).min(0.0));
    Viewport {
        x: x - shift_left + shift_right,
        y: y - shift_top + shift_bottom,
        zoom,
    }
}

/// Whether a measured size counts: `Boolean(width && height)` is false for 0 and
/// for `NaN`.
fn counted(size: f64) -> bool {
    !size.is_nan() && !equal(size, 0.0)
}

/// `fitView`: the viewport that holds the measured `nodes` in `pane`, or none
/// where there are no nodes. A node with no measured width or height (none, or
/// not a number) is not counted, and where none is, the bounds are the zero
/// rectangle.
#[must_use]
pub fn fit_view(nodes: &[Rect], pane: Size, padding: f64) -> Option<Viewport> {
    if nodes.is_empty() {
        return None;
    }
    let measured: Vec<Rect> = nodes
        .iter()
        .filter(|node| counted(node.width) && counted(node.height))
        .copied()
        .collect();
    Some(viewport_for_bounds(nodes_bounds(&measured), pane, padding))
}
