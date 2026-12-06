//! Where an edge meets a column, against `getHandleBounds` and
//! `getHandlePosition`.

use logic_diagram::geometry::{Point, Rect, Side, Size, handle_position, measure_handle};

use crate::corpus::{Edges, corpus};

const fn client(edges: &Edges) -> Rect {
    Rect {
        x: edges.left,
        y: edges.top,
        width: edges.width,
        height: edges.height,
    }
}

fn side(name: &str) -> Side {
    match name {
        "left" => Side::Left,
        "right" => Side::Right,
        "top" => Side::Top,
        _ => Side::Bottom,
    }
}

#[test]
fn a_handle_measured_in_its_node_is_where_xyflow_puts_it() {
    let rows = corpus().handles;
    assert!(rows.len() >= 80);
    let mut sides = std::collections::BTreeSet::new();
    for row in rows {
        for handle in row.list {
            let size = Size {
                width: handle.size[0],
                height: handle.size[1],
            };
            let measured = measure_handle(
                client(&handle.rect),
                client(&row.node),
                row.zoom,
                size,
                side(&handle.side),
            );
            let main = &handle.bounds;
            assert_eq!(
                [measured.x, measured.y, measured.width, measured.height],
                [main.x, main.y, main.width, main.height],
                "{}",
                handle.id
            );
            let at = handle_position(
                Point {
                    x: row.origin.x,
                    y: row.origin.y,
                },
                &measured,
            );
            assert_eq!(
                at,
                Point {
                    x: handle.position.x,
                    y: handle.position.y
                },
                "{} on {}",
                handle.id,
                handle.side
            );
            sides.insert(handle.side);
        }
    }
    assert_eq!(sides.len(), 4);
}
