//! Where an edge meets a node: a handle measured against its node, and its
//! position in the flow (`getHandleBounds`, `getHandlePosition`).

use super::types::{Point, Rect, Side, Size};

/// A handle as xyflow keeps it (`Handle`): where it is in its node, its size
/// and the side it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandleBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub side: Side,
}

/// A handle measured: `handle` and `node` are what the browser says of their
/// boxes (`getBoundingClientRect`, on the screen, so scaled by `zoom`), and
/// `size` is the handle's own size (`offsetWidth` and `offsetHeight`, which
/// the zoom does not scale).
#[must_use]
pub fn measure_handle(handle: Rect, node: Rect, zoom: f64, size: Size, side: Side) -> HandleBox {
    HandleBox {
        x: (handle.x - node.x) / zoom,
        y: (handle.y - node.y) / zoom,
        width: size.width,
        height: size.height,
        side,
    }
}

/// Where an edge meets `handle`, in the flow: the middle of the handle's outer
/// side (`getHandlePosition`). `node` is where the node is in the flow.
#[must_use]
pub fn handle_position(node: Point, handle: &HandleBox) -> Point {
    let (x, y) = (handle.x + node.x, handle.y + node.y);
    match handle.side {
        Side::Top => Point {
            x: x + handle.width / 2.0,
            y,
        },
        Side::Right => Point {
            x: x + handle.width,
            y: y + handle.height / 2.0,
        },
        Side::Bottom => Point {
            x: x + handle.width / 2.0,
            y: y + handle.height,
        },
        Side::Left => Point {
            x,
            y: y + handle.height / 2.0,
        },
    }
}
