//! The edge path, against `getSmoothStepPath`.

use logic_diagram::geometry::{
    Point, Side, SmoothStepOptions, relationship_path, smooth_step_path,
};

use crate::corpus::{Path, corpus};

fn side(name: &str) -> Side {
    match name {
        "left" => Side::Left,
        "right" => Side::Right,
        "top" => Side::Top,
        _ => Side::Bottom,
    }
}

const fn at(xy: [f64; 2]) -> Point {
    Point { x: xy[0], y: xy[1] }
}

fn options(row: &Path) -> SmoothStepOptions {
    let standard = SmoothStepOptions::default();
    SmoothStepOptions {
        source_side: side(&row.source_side),
        target_side: side(&row.target_side),
        border_radius: row.options.border_radius.unwrap_or(standard.border_radius),
        offset: row.options.offset.unwrap_or(standard.offset),
        step_position: row.options.step_position.unwrap_or(standard.step_position),
    }
}

#[test]
fn the_path_is_what_get_smooth_step_path_answers_for_every_pair_of_sides() {
    let rows = corpus().path;
    assert!(rows.len() > 1500);
    for row in rows {
        let got = smooth_step_path(at(row.source), at(row.target), &options(&row));
        let what = format!(
            "{:?} {} to {:?} {}",
            row.source, row.source_side, row.target, row.target_side
        );
        assert_eq!(got.path, row.d, "{what}");
        assert_eq!([got.label.x, got.label.y], row.label, "{what}");
        assert_eq!([got.offset_x, got.offset_y], row.offset, "{what}");
    }
}

#[test]
fn the_relationship_edge_runs_from_the_right_of_one_handle_to_the_left_of_the_other() {
    let rows = corpus().relationship;
    assert!(rows.len() >= 150);
    for row in rows {
        let got = relationship_path(at(row.source), at(row.target));
        assert_eq!(got.path, row.d, "{:?} to {:?}", row.source, row.target);
        assert_eq!([got.label.x, got.label.y], row.label);
        assert_eq!([got.offset_x, got.offset_y], row.offset);
    }
}
