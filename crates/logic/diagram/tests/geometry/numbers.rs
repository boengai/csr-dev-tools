//! `Number#toString`, for the numbers of an edge path.

use logic_diagram::geometry::js_number;

use crate::corpus::corpus;

#[test]
fn a_number_is_written_as_javascript_writes_it() {
    let numbers = corpus().numbers;
    assert!(numbers.len() > 300);
    for row in numbers {
        assert_eq!(js_number(row.value), row.text, "{}", row.value);
    }
}

#[test]
fn what_is_not_a_finite_number_is_written_as_javascript_writes_it() {
    assert_eq!(js_number(f64::NAN), "NaN");
    assert_eq!(js_number(f64::INFINITY), "Infinity");
    assert_eq!(js_number(f64::NEG_INFINITY), "-Infinity");
    assert_eq!(js_number(-0.0), "0");
}
