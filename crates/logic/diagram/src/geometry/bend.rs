//! The rounded corner of an edge path (`getBend`).

use super::number::{equal, js_number, min};
use super::types::Point;

/// A point as `[x, y]`, so that an axis is an index.
pub(super) type V = [f64; 2];

fn distance(from: V, to: V) -> f64 {
    // Not `hypot`: `Math.sqrt` of the sum of squares rounds differently.
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    (dx * dx + dy * dy).sqrt()
}

/// The corner at `corner` of the path `prev`, `corner`, `next` (`getBend`).
pub(super) fn bend(prev: V, corner: V, next: V, size: f64) -> String {
    let radius = min(
        min(distance(prev, corner) / 2.0, distance(corner, next) / 2.0),
        size,
    );
    let [x, y] = corner;
    let n = js_number;
    if (equal(prev[0], x) && equal(x, next[0])) || (equal(prev[1], y) && equal(y, next[1])) {
        return format!("L{} {}", n(x), n(y));
    }
    if equal(prev[1], y) {
        let along_x = if prev[0] < next[0] { -1.0 } else { 1.0 };
        // `prev` is level with the corner, so `next` is not: above or below it.
        let along_y = (next[1] - y).signum();
        return format!(
            "L {},{}Q {},{} {},{}",
            n(x + radius * along_x),
            n(y),
            n(x),
            n(y),
            n(x),
            n(y + radius * along_y)
        );
    }
    let along_x = if prev[0] < next[0] { 1.0 } else { -1.0 };
    let along_y = if prev[1] < next[1] { -1.0 } else { 1.0 };
    format!(
        "L {},{}Q {},{} {},{}",
        n(x),
        n(y + radius * along_y),
        n(x),
        n(y),
        n(x + radius * along_x),
        n(y)
    )
}

/// The corner at `corner` of the path `prev`, `corner`, `next`, rounded by at most `size`
/// (`getBend` of `@xyflow/system`, which does not export it).
#[must_use]
pub fn corner_path(prev: Point, corner: Point, next: Point, size: f64) -> String {
    bend(
        [prev.x, prev.y],
        [corner.x, corner.y],
        [next.x, next.y],
        size,
    )
}
