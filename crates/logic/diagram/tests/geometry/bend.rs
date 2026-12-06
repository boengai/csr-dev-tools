//! The corner of an edge path, against `getBend`, which `@xyflow/system` does
//! not export: the corpus runs its source text from the dist file.

use logic_diagram::geometry::{Point, corner_path};

use crate::corpus::corpus;

const fn at(xy: [f64; 2]) -> Point {
    Point { x: xy[0], y: xy[1] }
}

#[test]
fn a_corner_is_what_get_bend_answers_even_where_the_path_doubles_back() {
    let rows = corpus().bends;
    assert!(rows.len() >= 1500);
    for row in rows {
        let got = corner_path(at(row.prev), at(row.corner), at(row.next), row.size);
        assert_eq!(
            got, row.text,
            "{:?} {:?} {:?} {}",
            row.prev, row.corner, row.next, row.size
        );
    }
}

#[test]
fn a_corner_with_a_coordinate_that_is_not_a_number_is_written_as_get_bend_writes_it() {
    // Math.min is NaN if one of its arguments is, so the corner is NaN too.
    let at = |x: f64, y: f64| Point { x, y };
    let nan = f64::NAN;
    let bend = |prev, corner, next, size| corner_path(prev, corner, next, size);
    assert_eq!(
        bend(at(nan, 0.0), at(0.0, 0.0), at(5.0, 5.0), 5.0),
        "L NaN,0Q 0,0 0,NaN"
    );
    assert_eq!(
        bend(at(0.0, 0.0), at(5.0, 0.0), at(5.0, nan), 4.0),
        "L NaN,0Q 5,0 5,NaN"
    );
    assert_eq!(
        bend(at(0.0, 0.0), at(5.0, 0.0), at(5.0, 5.0), nan),
        "L NaN,0Q 5,0 5,NaN"
    );
}
