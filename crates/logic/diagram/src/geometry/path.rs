//! The edge between two columns (`getSmoothStepPath`), with the offsets
//! DB Diagram's `RelationshipEdge` gives it.

use std::cmp::Ordering;

use super::bend::{V, bend};
use super::number::{equal, js_number};
use super::types::{Point, Side};

/// A handle's CSS size is 10 px, and an edge ends at its outer side: this much
/// is cut off the source and added to the target (`HANDLE_HALF`).
pub const EDGE_HANDLE_HALF: f64 = 5.0;

/// What `getSmoothStepPath` takes besides the two ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmoothStepOptions {
    pub source_side: Side,
    pub target_side: Side,
    pub border_radius: f64,
    /// How far the path leaves each handle straight, before it bends.
    pub offset: f64,
    pub step_position: f64,
}

impl Default for SmoothStepOptions {
    fn default() -> Self {
        Self {
            source_side: Side::Bottom,
            target_side: Side::Top,
            border_radius: 5.0,
            offset: 20.0,
            step_position: 0.5,
        }
    }
}

/// An edge path and where its label goes.
#[derive(Clone, Debug, PartialEq)]
pub struct SmoothStep {
    /// The `d` of the `svg` path, written as JavaScript writes numbers.
    pub path: String,
    pub label: Point,
    pub offset_x: f64,
    pub offset_y: f64,
}

fn gap(from: V, direction: V, offset: f64) -> V {
    [
        from[0] + direction[0] * offset,
        from[1] + direction[1] * offset,
    ]
}

fn same_point(a: V, b: V) -> bool {
    equal(a[0], b[0]) && equal(a[1], b[1])
}

/// Both ends, each a gap away from its handle, and the way the path runs.
struct Ends {
    source: V,
    target: V,
    source_direction: V,
    target_direction: V,
    source_gapped: V,
    target_gapped: V,
    /// 0 where the path runs along x, 1 along y.
    axis: usize,
    /// The sign of its run along `axis`.
    current: f64,
}

/// Handles that face each other: the path crosses in the middle.
fn between(ends: &Ends, step: f64) -> (Vec<V>, V) {
    let (sg, tg, axis) = (ends.source_gapped, ends.target_gapped, ends.axis);
    let center = if axis == 0 {
        [sg[0] + (tg[0] - sg[0]) * step, f64::midpoint(sg[1], tg[1])]
    } else {
        [f64::midpoint(sg[0], tg[0]), sg[1] + (tg[1] - sg[1]) * step]
    };
    let vertical = vec![[center[0], sg[1]], [center[0], tg[1]]];
    let horizontal = vec![[sg[0], center[1]], [tg[0], center[1]]];
    let forward = equal(ends.source_direction[axis], ends.current);
    (
        if forward == (axis == 0) {
            vertical
        } else {
            horizontal
        },
        center,
    )
}

/// Handles on the same side, or on sides at a right angle: one corner, and how
/// far to push the two ends apart where they would meet.
fn around(ends: &Ends, offset: f64, same_side: bool) -> (Vec<V>, V, [V; 2]) {
    let (sg, tg, axis) = (ends.source_gapped, ends.target_gapped, ends.axis);
    let (sd, td) = (ends.source_direction, ends.target_direction);
    let source_target = [sg[0], tg[1]];
    let target_source = [tg[0], sg[1]];
    let forward = equal(sd[axis], ends.current);
    let mut corner = if forward == (axis == 0) {
        target_source
    } else {
        source_target
    };
    let mut shifts = [[0.0; 2]; 2];
    if same_side {
        let diff = (ends.source[axis] - ends.target[axis]).abs();
        if diff <= offset {
            let shift = (offset - 1.0).min(offset - diff);
            let (side, gapped, end) = if forward {
                (0, sg, ends.source)
            } else {
                (1, tg, ends.target)
            };
            shifts[side][axis] = (if gapped[axis] > end[axis] { -1.0 } else { 1.0 }) * shift;
        }
    } else {
        let opposite = 1 - axis;
        let same = equal(sd[axis], td[opposite]);
        // The corner flips when the gapped ends are apart on the other axis, the way round
        // the directions say; when they are level the corners lie on the one line.
        let wanted = if equal(sd[axis], 1.0) == same {
            Ordering::Less
        } else {
            Ordering::Greater
        };
        let flip = sg[opposite].partial_cmp(&tg[opposite]) == Some(wanted);
        if flip {
            corner = if axis == 0 {
                source_target
            } else {
                target_source
            };
        }
    }
    let from = [sg[0] + shifts[0][0], sg[1] + shifts[0][1]];
    let to = [tg[0] + shifts[1][0], tg[1] + shifts[1][1]];
    let reach_x = (from[0] - corner[0]).abs().max((to[0] - corner[0]).abs());
    let reach_y = (from[1] - corner[1]).abs().max((to[1] - corner[1]).abs());
    let center = if reach_x >= reach_y {
        [f64::midpoint(from[0], to[0]), corner[1]]
    } else {
        [corner[0], f64::midpoint(from[1], to[1])]
    };
    (vec![corner], center, shifts)
}

/// The corners of the path and the middle of its longest side (`getPoints`).
fn points(source: V, target: V, options: &SmoothStepOptions) -> (Vec<V>, V) {
    let (sd, td) = (
        options.source_side.direction(),
        options.target_side.direction(),
    );
    let sd = [sd.0, sd.1];
    let td = [td.0, td.1];
    let source_gapped = gap(source, sd, options.offset);
    let target_gapped = gap(target, td, options.offset);
    let horizontal = matches!(options.source_side, Side::Left | Side::Right);
    let axis = usize::from(!horizontal);
    let current = if source_gapped[axis] < target_gapped[axis] {
        1.0
    } else {
        -1.0
    };
    let ends = Ends {
        source,
        target,
        source_direction: sd,
        target_direction: td,
        source_gapped,
        target_gapped,
        axis,
        current,
    };
    let facing = equal(sd[axis], -td[axis]);
    let (corners, center, shifts) = if facing {
        let (corners, center) = between(&ends, options.step_position);
        (corners, center, [[0.0; 2]; 2])
    } else {
        around(
            &ends,
            options.offset,
            options.source_side == options.target_side,
        )
    };
    let first = [
        source_gapped[0] + shifts[0][0],
        source_gapped[1] + shifts[0][1],
    ];
    let last = [
        target_gapped[0] + shifts[1][0],
        target_gapped[1] + shifts[1][1],
    ];
    let mut all = vec![source];
    if corners
        .first()
        .is_some_and(|corner| !same_point(first, *corner))
    {
        all.push(first);
    }
    all.extend(corners.iter().copied());
    if corners
        .last()
        .is_some_and(|corner| !same_point(last, *corner))
    {
        all.push(last);
    }
    all.push(target);
    (all, center)
}

/// `getSmoothStepPath`: the path from `source` to `target`, with rounded
/// corners, and the point and offsets its label takes.
#[must_use]
pub fn smooth_step_path(source: Point, target: Point, options: &SmoothStepOptions) -> SmoothStep {
    let (corners, label) = points([source.x, source.y], [target.x, target.y], options);
    let mut path = corners.first().map_or_else(String::new, |at| {
        format!("M{} {}", js_number(at[0]), js_number(at[1]))
    });
    for window in corners.windows(3) {
        if let [prev, corner, next] = window {
            path = format!(
                "{path}{}",
                bend(*prev, *corner, *next, options.border_radius)
            );
        }
    }
    if let Some(end) = corners.last() {
        path = format!("{path}L{} {}", js_number(end[0]), js_number(end[1]));
    }
    SmoothStep {
        path,
        label: Point {
            x: label[0],
            y: label[1],
        },
        offset_x: (target.x - source.x).abs() / 2.0,
        offset_y: (target.y - source.y).abs() / 2.0,
    }
}

/// `RelationshipEdge`'s path: from the right of the source column's handle to
/// the left of the target's, `source` and `target` being where the handles'
/// sides are.
#[must_use]
pub fn relationship_path(source: Point, target: Point) -> SmoothStep {
    let options = SmoothStepOptions {
        source_side: Side::Right,
        target_side: Side::Left,
        ..SmoothStepOptions::default()
    };
    let start = Point {
        x: source.x - EDGE_HANDLE_HALF,
        y: source.y,
    };
    let end = Point {
        x: target.x + EDGE_HANDLE_HALF,
        y: target.y,
    };
    smooth_step_path(start, end, &options)
}
