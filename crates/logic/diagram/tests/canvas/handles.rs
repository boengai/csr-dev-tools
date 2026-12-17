//! Where the handles are, and the line drawn from one.

use logic_diagram::canvas::{
    NodeSize, connection_path, handle_center, handle_edge, handles_of, side_of,
};
use logic_diagram::geometry::{Point, Side};
use logic_diagram::{HandleKind, Position, document_to_flow};

use crate::documents::related_tables;

const SIZE: NodeSize = NodeSize {
    width: 220.0,
    height: 102.0,
    header: 40.0,
    rows: 60.0,
};
const TABLE: Position = Position { x: 100.0, y: 200.0 };

fn at(x: f64, y: f64) -> Point {
    Point { x, y }
}

#[test]
fn a_handle_sits_on_its_tables_edge_half_way_down_its_row() {
    let center = |row, kind| handle_center(TABLE, SIZE, 2, row, kind);
    assert_eq!(center(0, HandleKind::Target), at(101.0, 255.5));
    assert_eq!(center(1, HandleKind::Source), at(319.0, 285.5));
    // A table with no column has no row to divide by.
    assert_eq!(
        handle_center(TABLE, SIZE, 0, 0, HandleKind::Target),
        at(101.0, 270.5)
    );
}

#[test]
fn a_line_meets_a_handle_on_its_outer_side() {
    assert_eq!(handle_edge(at(10.0, 4.0), HandleKind::Target), at(5.0, 4.0));
    assert_eq!(
        handle_edge(at(10.0, 4.0), HandleKind::Source),
        at(15.0, 4.0)
    );
    assert_eq!(side_of(HandleKind::Target), Side::Left);
    assert_eq!(side_of(HandleKind::Source), Side::Right);
}

#[test]
fn every_column_has_a_target_and_a_source_handle() {
    let flow = document_to_flow(&related_tables());
    let posts = &flow.nodes[1];
    let handles: Vec<_> = handles_of(posts, TABLE, SIZE).collect();
    let named: Vec<_> = handles
        .iter()
        .map(|handle| {
            (
                handle.id.table.as_str(),
                handle.id.column.as_str(),
                handle.id.kind,
                handle.center,
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            ("t_2", "c_2", HandleKind::Target, at(101.0, 255.5)),
            ("t_2", "c_2", HandleKind::Source, at(319.0, 255.5)),
            ("t_2", "c_3", HandleKind::Target, at(101.0, 285.5)),
            ("t_2", "c_3", HandleKind::Source, at(319.0, 285.5)),
        ]
    );
}

#[test]
fn the_line_bends_half_way_to_an_end_ahead_of_it() {
    assert_eq!(
        connection_path(at(0.0, 0.0), Side::Right, at(100.0, 50.0)),
        "M0,0 C50,0 50,50 100,50"
    );
    assert_eq!(
        connection_path(at(0.0, 0.0), Side::Left, at(-100.0, 50.0)),
        "M0,0 C-50,0 -50,50 -100,50"
    );
}

#[test]
fn the_line_is_measured_from_where_it_starts() {
    assert_eq!(
        connection_path(at(10.0, 20.0), Side::Right, at(110.0, 70.0)),
        "M10,20 C60,20 60,70 110,70"
    );
    assert_eq!(
        connection_path(at(10.0, 20.0), Side::Left, at(-90.0, 70.0)),
        "M10,20 C-40,20 -40,70 -90,70"
    );
}

#[test]
fn the_line_curves_back_to_an_end_behind_it() {
    assert_eq!(
        connection_path(at(0.0, 0.0), Side::Right, at(-16.0, 10.0)),
        "M0,0 C25,0 -41,10 -16,10"
    );
    assert_eq!(
        connection_path(at(0.0, 0.0), Side::Left, at(16.0, 10.0)),
        "M0,0 C-25,0 41,10 16,10"
    );
}
