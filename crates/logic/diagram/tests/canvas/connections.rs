//! Which handle a connection ends on, and the relation it makes.

use logic_diagram::canvas::{CONNECTION_RADIUS, Handle, HandleId, closest_handle, connection};
use logic_diagram::geometry::Point;
use logic_diagram::{ColumnRef, HandleKind, RelationKind};

fn id(column: &str, kind: HandleKind) -> HandleId {
    HandleId {
        table: format!("table of {column}"),
        column: column.to_owned(),
        kind,
    }
}

fn target(column: &str, x: f64, y: f64) -> Handle {
    Handle {
        id: id(column, HandleKind::Target),
        center: Point { x, y },
    }
}

/// The column of the handle a connection takes. Each handle is placed from the
/// pointer, which is not at the origin.
fn taken(handles: &[Handle]) -> Option<String> {
    let from = id("from", HandleKind::Source);
    let pointer = Point { x: 300.0, y: -70.0 };
    let placed: Vec<Handle> = handles
        .iter()
        .map(|handle| Handle {
            id: handle.id.clone(),
            center: Point {
                x: pointer.x + handle.center.x,
                y: pointer.y + handle.center.y,
            },
        })
        .collect();
    closest_handle(pointer, &placed, &from).map(|handle| handle.id.column.clone())
}

#[test]
fn a_connection_ends_on_the_nearest_handle_within_the_radius() {
    assert!((CONNECTION_RADIUS - 20.0).abs() < f64::EPSILON);
    assert_eq!(taken(&[target("far", 24.0, 0.0)]), None);
    assert_eq!(taken(&[target("edge", 0.0, 20.0)]), Some("edge".to_owned()));
    let two = [target("further", 16.0, 0.0), target("nearer", 0.0, -12.0)];
    assert_eq!(taken(&two), Some("nearer".to_owned()));
}

#[test]
fn the_handle_under_the_pointer_wins_over_a_nearer_one() {
    for corner in [(5.0, 4.9), (4.9, 5.0), (-5.0, -5.0)] {
        let two = [
            target("beside", 6.0, 0.0),
            target("under", corner.0, corner.1),
        ];
        assert_eq!(taken(&two), Some("under".to_owned()), "{corner:?}");
    }
    // In line with the pointer one way only is not under it.
    for column in [(0.0, 12.0), (12.0, 0.0)] {
        let two = [
            target("aligned", column.0, column.1),
            target("nearer", 7.0, 7.0),
        ];
        assert_eq!(taken(&two), Some("nearer".to_owned()), "{column:?}");
    }
}

#[test]
fn of_two_handles_under_the_pointer_the_one_drawn_on_top_is_taken() {
    let hidden = target("hidden", 1.0, 0.0);
    let top = target("top", 4.0, 4.0);
    assert_eq!(taken(&[hidden, top]), Some("top".to_owned()));
}

#[test]
fn a_connection_never_ends_where_it_started() {
    let start = Handle {
        id: id("from", HandleKind::Source),
        center: Point { x: 0.0, y: 0.0 },
    };
    assert_eq!(taken(std::slice::from_ref(&start)), None);
    assert_eq!(
        taken(&[start, target("other", 10.0, 0.0)]),
        Some("other".to_owned())
    );
}

#[test]
fn of_two_handles_as_near_the_one_of_the_other_kind_is_taken() {
    let same = Handle {
        id: id("same", HandleKind::Source),
        center: Point { x: 0.0, y: 10.0 },
    };
    let other = target("other", 0.0, -10.0);
    assert_eq!(
        taken(&[same.clone(), other.clone()]),
        Some("other".to_owned())
    );
    assert_eq!(taken(&[other, same]), Some("other".to_owned()));
}

#[test]
fn a_source_and_a_target_make_a_one_to_many_from_the_source() {
    let (source, target) = (id("a", HandleKind::Source), id("b", HandleKind::Target));
    let end = |column: &str| ColumnRef {
        table_id: format!("table of {column}"),
        column_id: column.to_owned(),
    };
    for (first, second) in [(&source, &target), (&target, &source)] {
        let made =
            connection(first, second).map(|relation| (relation.from, relation.to, relation.kind));
        assert_eq!(made, Some((end("a"), end("b"), RelationKind::OneToMany)));
    }
}

#[test]
fn two_handles_of_a_kind_make_nothing() {
    for kind in [HandleKind::Source, HandleKind::Target] {
        assert!(connection(&id("a", kind), &id("b", kind)).is_none());
    }
}
