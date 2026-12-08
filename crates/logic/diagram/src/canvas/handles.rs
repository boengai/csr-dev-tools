//! The two handles of each column row: where they are, which one a connection
//! ends on, and the relation it makes.

use crate::document::ColumnRef;
use crate::geometry::{Point, Side, js_number};
use crate::operations::relations::NewRelation;
use crate::projections::{FlowNode, HandleKind};
use crate::schema::{Position, RelationKind};

/// How close, in diagram units, a dragged connection ends on a handle.
pub const CONNECTION_RADIUS: f64 = 20.0;
/// Half a handle's 10 px.
const HALF: f64 = 5.0;
/// The width of a table's border, and of the line under a row.
const BORDER: f64 = 1.0;

/// What a drawn table measures: its own box, its header's height and the
/// height of its column rows together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeSize {
    pub width: f64,
    pub height: f64,
    pub header: f64,
    pub rows: f64,
}

/// Which handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandleId {
    pub table: String,
    pub column: String,
    pub kind: HandleKind,
}

/// A handle and where its middle is in the diagram.
#[derive(Clone, Debug, PartialEq)]
pub struct Handle {
    pub id: HandleId,
    pub center: Point,
}

/// A target handle is on a table's left, a source handle on its right.
#[must_use]
pub const fn side_of(kind: HandleKind) -> Side {
    match kind {
        HandleKind::Target => Side::Left,
        HandleKind::Source => Side::Right,
    }
}

/// The middle of the handle of row `row` of `count`. The rows are alike, and a
/// handle sits on its table's edge, inside the border, half way down the row
/// above the row's own line.
#[must_use]
pub fn handle_center(
    table: Position,
    size: NodeSize,
    count: usize,
    row: usize,
    kind: HandleKind,
) -> Point {
    let number = |value: usize| f64::from(u32::try_from(value).unwrap_or(u32::MAX));
    let height = size.rows / number(count.max(1));
    let x = match kind {
        HandleKind::Target => BORDER,
        HandleKind::Source => size.width - BORDER,
    };
    Point {
        x: table.x + x,
        y: table.y + BORDER + size.header + height * number(row) + (height - BORDER) / 2.0,
    }
}

/// Where an edge or a connection line meets a handle: the middle of its outer
/// side (`getHandlePosition`).
#[must_use]
pub fn handle_edge(center: Point, kind: HandleKind) -> Point {
    let x = match kind {
        HandleKind::Target => center.x - HALF,
        HandleKind::Source => center.x + HALF,
    };
    Point { x, y: center.y }
}

/// Every handle of `node`, drawn at `at` with `size`.
pub fn handles_of(node: &FlowNode, at: Position, size: NodeSize) -> impl Iterator<Item = Handle> {
    let count = node.columns.len();
    node.columns
        .iter()
        .enumerate()
        .flat_map(move |(row, column)| {
            [HandleKind::Target, HandleKind::Source].map(|kind| Handle {
                id: HandleId {
                    table: node.id.clone(),
                    column: column.id.clone(),
                    kind,
                },
                center: handle_center(at, size, count, row, kind),
            })
        })
}

/// The handle a connection from `from` is on with the pointer at `at`: the one
/// under the pointer, or else the nearest within [`CONNECTION_RADIUS`]. Of two
/// under the pointer it is the later of `handles`, which is the one drawn on
/// top. It may be one that cannot be connected to, and then no other is taken.
#[must_use]
pub fn closest_handle<'a>(at: Point, handles: &'a [Handle], from: &HandleId) -> Option<&'a Handle> {
    let others = || handles.iter().filter(|handle| handle.id != *from);
    let distance = |handle: &Handle| (handle.center.x - at.x).hypot(handle.center.y - at.y);
    let under = |handle: &&Handle| {
        (handle.center.x - at.x).abs() <= HALF && (handle.center.y - at.y).abs() <= HALF
    };
    let near = others().filter(|handle| distance(handle) <= CONNECTION_RADIUS);
    // Of two as near as each other, the one of the other kind.
    let rank = |a: &&Handle, b: &&Handle| {
        let kind = |handle: &Handle| handle.id.kind == from.kind;
        distance(a)
            .total_cmp(&distance(b))
            .then_with(|| kind(a).cmp(&kind(b)))
    };
    others().rfind(under).or_else(|| near.min_by(rank))
}

/// The relation a connection between two handles makes, one to many from the
/// source handle to the target handle, or `None` for two of one kind.
#[must_use]
pub fn connection(a: &HandleId, b: &HandleId) -> Option<NewRelation> {
    let (source, target) = match (a.kind, b.kind) {
        (HandleKind::Source, HandleKind::Target) => (a, b),
        (HandleKind::Target, HandleKind::Source) => (b, a),
        _ => return None,
    };
    let end = |handle: &HandleId| ColumnRef {
        table_id: handle.table.clone(),
        column_id: handle.column.clone(),
    };
    Some(NewRelation {
        from: end(source),
        to: end(target),
        kind: RelationKind::OneToMany,
    })
}

/// The line drawn while a connection is dragged (`getBezierPath`): from the
/// handle's outer side on `side` to `to`.
#[must_use]
pub fn connection_path(from: Point, side: Side, to: Point) -> String {
    // Half way where the other end is ahead, and a curve back where it is not.
    let reach = |distance: f64| {
        if distance >= 0.0 {
            0.5 * distance
        } else {
            0.25 * 25.0 * (-distance).sqrt()
        }
    };
    let (out, back) = match side {
        Side::Left => (-reach(from.x - to.x), reach(from.x - to.x)),
        _ => (reach(to.x - from.x), -reach(to.x - from.x)),
    };
    let n = js_number;
    format!(
        "M{},{} C{},{} {},{} {},{}",
        n(from.x),
        n(from.y),
        n(from.x + out),
        n(from.y),
        n(to.x + back),
        n(to.y),
        n(to.x),
        n(to.y)
    )
}
