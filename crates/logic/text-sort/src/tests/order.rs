//! The orders: the locale's, and the numeric one's.

use super::*;

/// What the comparison says goes by the line it is handed: A → Z asks it of
/// `a` against `b`, Z → A of `b` against `a`.
#[test]
fn the_locale_order_is_the_one_the_caller_passes() {
    let shortest_first = |a: &str, b: &str| a.len().cmp(&b.len());
    let lines = "ccc\nb\naa";
    let az = sort_and_process_text(lines, with_mode(SortMode::Az), shortest_first);
    let za = sort_and_process_text(lines, with_mode(SortMode::Za), shortest_first);
    assert_eq!(az.output, "b\naa\nccc");
    assert_eq!(za.output, "ccc\naa\nb");
}

/// A comparison that calls lines equal leaves them as they were, in both
/// directions.
#[test]
fn lines_the_locale_calls_equal_keep_their_order() {
    let all_equal = |_: &str, _: &str| Ordering::Equal;
    for mode in [SortMode::Az, SortMode::Za] {
        let sorted = sort_and_process_text("b\na\nc", with_mode(mode), all_equal);
        assert_eq!(sorted.output, "b\na\nc");
    }
}

#[test]
fn numeric_reads_the_number_a_line_starts_with() {
    assert_eq!(
        output(
            "5 apples\n-3\n+2.5x\n.5\n1e2\n0x10\n3.",
            with_mode(SortMode::Numeric)
        ),
        "-3\n0x10\n.5\n+2.5x\n3.\n5 apples\n1e2"
    );
}

#[test]
fn numeric_puts_the_lines_that_are_not_numbers_last_in_locale_order() {
    let reverse = |a: &str, b: &str| b.cmp(a);
    let sorted = sort_and_process_text("b\n3\na\nc\n1", with_mode(SortMode::Numeric), reverse);
    assert_eq!(sorted.output, "1\n3\nc\nb\na");
    let numbers_first = sort_and_process_text("x\n1\ny", with_mode(SortMode::Numeric), reverse);
    assert_eq!(numbers_first.output, "1\ny\nx");
}

#[test]
fn numeric_orders_the_infinities() {
    assert_eq!(
        output(
            "Infinity\n5\n-Infinity\n+Infinity\ninfinity\nInfinityx",
            with_mode(SortMode::Numeric)
        ),
        "-Infinity\n5\nInfinity\n+Infinity\nInfinityx\ninfinity"
    );
}

#[test]
fn numeric_skips_the_whitespace_before_a_number() {
    assert_eq!(
        output(
            "\u{a0}2\n\t1\n\u{feff}\u{2028}0",
            with_mode(SortMode::Numeric)
        ),
        "\u{feff}\u{2028}0\n\t1\n\u{a0}2"
    );
}
