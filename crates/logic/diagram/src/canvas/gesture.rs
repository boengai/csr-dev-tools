//! A press that becomes a drag.

use crate::geometry::{Point, Viewport};
use crate::schema::Position;

/// Whether a pointer pressed at `from` and now at `to`, both in screen pixels,
/// has moved far enough to drag: more than 1 px (`nodeDragThreshold`).
#[must_use]
pub fn past_drag_threshold(from: Point, to: Point) -> bool {
    (to.x - from.x).hypot(to.y - from.y) > 1.0
}

/// Where a table is while it is dragged: the pointer, in the pane's pixels,
/// taken to the diagram, less where on the table it holds it.
#[must_use]
pub fn dragged_to(viewport: Viewport, pointer: Point, grip: Point) -> Position {
    let at = viewport.to_flow(pointer);
    Position {
        x: at.x - grip.x,
        y: at.y - grip.y,
    }
}
