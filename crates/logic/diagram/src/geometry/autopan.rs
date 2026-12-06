//! How far the pane pans each frame while a node is dragged to its edge
//! (`calcAutoPan`).

use super::number::clamp;
use super::types::{Point, Size};

/// `autoPanSpeed` of React Flow: pixels per frame at the very edge.
pub const AUTO_PAN_SPEED: f64 = 15.0;
/// How deep into the pane, in pixels, the pointer is before the pane pans.
pub const AUTO_PAN_BAND: f64 = 40.0;

/// One axis: how deep `value` is into the band of `distance` at the start
/// (`min`) or at the end (`max`) of the axis, from 1 to `distance` and signed
/// against the pan, as a fraction of `distance`; zero in the middle.
fn velocity(value: f64, min: f64, max: f64) -> f64 {
    if value < min {
        clamp((value - min).abs(), 1.0, min) / min
    } else if value > max {
        -clamp((value - max).abs(), 1.0, min) / min
    } else {
        0.0
    }
}

/// `calcAutoPan(pos, bounds, speed, distance)`: how far to pan on each axis,
/// for a pointer at `pos` in a pane of `bounds`.
#[must_use]
pub fn calc_auto_pan(pos: Point, bounds: Size, speed: f64, distance: f64) -> (f64, f64) {
    (
        velocity(pos.x, distance, bounds.width - distance) * speed,
        velocity(pos.y, distance, bounds.height - distance) * speed,
    )
}

/// The step of one frame with React Flow's own speed and band: 15 times the
/// depth over 40 on each axis, the depth into the 40 px band clamped to 1..=40,
/// and 0 outside the band. A positive step pans the flow right or down, so the
/// canvas moves a dragged node by the step over the zoom the other way. It is
/// a function of one pointer: the frame timer is the caller's.
#[must_use]
pub fn auto_pan_step(pointer: Point, pane: Size) -> (f64, f64) {
    calc_auto_pan(pointer, pane, AUTO_PAN_SPEED, AUTO_PAN_BAND)
}
