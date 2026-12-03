//! `sanitizeIterationCount`, and the preview's own reading of the same box.

use super::*;
use crate::preview::preview_iterations;

#[test]
fn infinite_is_kept() {
    assert_eq!(iterations("infinite"), "infinite");
}

#[test]
fn a_number_above_zero_is_written_as_javascript_writes_it() {
    for (text, css) in [
        ("1", "1"),
        ("3", "3"),
        ("2.5", "2.5"),
        (" 2 ", "2"),
        ("1e3", "1000"),
        ("1E2", "100"),
        (".5", "0.5"),
        ("5.", "5"),
        ("+4", "4"),
        ("0x10", "16"),
        ("0b11", "3"),
        ("0o17", "15"),
        ("1e21", "1e+21"),
        ("1e-7", "1e-7"),
        ("0.1", "0.1"),
    ] {
        assert_eq!(iterations(text), css, "{text:?}");
    }
}

#[test]
fn anything_else_is_one() {
    for text in [
        "",
        "  ",
        "0",
        "-0",
        "-1",
        "-5",
        "abc",
        "Infinity",
        "-Infinity",
        "NaN",
        "Infinite",
        "INFINITE",
        "infinite ",
        "1 2",
        "1,5",
        "1_0",
        "1; background: red",
        "} * { x: y",
        "1e400",
        "-1e400",
        "0x",
        "--1",
    ] {
        assert_eq!(iterations(text), "1", "{text:?}");
    }
}

#[test]
fn the_preview_keeps_what_was_typed_when_it_reads_as_a_number_above_zero() {
    for text in [
        "infinite", "3", " 2 ", "1e3", "0x10", "5.", ".5", "Infinity", "+4", "1e400",
    ] {
        assert_eq!(preview_iterations(text), text, "{text:?}");
    }
}

#[test]
fn the_preview_writes_one_for_the_rest() {
    for text in [
        "",
        "0",
        "-1",
        "abc",
        "NaN",
        "-Infinity",
        "Infinite",
        "1 2",
        "1; a: b",
        "-0",
    ] {
        assert_eq!(preview_iterations(text), "1", "{text:?}");
    }
}
