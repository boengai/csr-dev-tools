//! The note, as `main`'s `JavaScriptMinifier.tsx` writes it.

use super::*;

#[test]
fn the_note_gives_both_sizes_and_the_share_saved() {
    assert_eq!(note("a  b", "a b"), "4 B → 3 B (25.0% savings)");
    assert_eq!(note("abcd", "abcd"), "4 B → 4 B (0.0% savings)");
    assert_eq!(note("abcd", "abcdef"), "4 B → 6 B (-50.0% savings)");
}

/// The size is the bytes of UTF-8, as `new Blob([text]).size`.
#[test]
fn the_sizes_are_bytes_not_characters() {
    assert_eq!(note("é  é", "é é"), "6 B → 5 B (16.7% savings)");
    assert_eq!(note("😀 😀", "😀"), "9 B → 4 B (55.6% savings)");
}

#[test]
fn a_source_of_no_bytes_saves_nothing() {
    assert_eq!(note("", "x"), "0 B → 1 B (0% savings)");
}

/// JavaScript's `toFixed(1)` takes the larger magnitude on a tie, where Rust's
/// formatting takes the even digit: `(12.25).toFixed(1)` is `"12.3"`,
/// `(0.25).toFixed(1)` is `"0.3"` and `(-12.25).toFixed(1)` is `"-12.3"`.
#[test]
fn a_tie_rounds_away_from_zero() {
    assert_eq!(to_fixed_1(12.25), "12.3");
    assert_eq!(to_fixed_1(0.25), "0.3");
    assert_eq!(to_fixed_1(0.75), "0.8");
    assert_eq!(to_fixed_1(-12.25), "-12.3");
    assert_eq!(to_fixed_1(-0.25), "-0.3");
    assert_eq!(to_fixed_1(33.75), "33.8");
}

#[test]
fn a_number_that_is_no_tie_rounds_to_the_nearest_tenth() {
    assert_eq!(to_fixed_1(12.0), "12.0");
    assert_eq!(to_fixed_1(12.5), "12.5");
    assert_eq!(to_fixed_1(12.24), "12.2");
    assert_eq!(to_fixed_1(12.26), "12.3");
    // `0.15` is a hair below 0.15 in binary, so it is no tie.
    assert_eq!(to_fixed_1(0.15), "0.1");
    assert_eq!(to_fixed_1(-0.01), "-0.0");
    assert_eq!(to_fixed_1(100.0), "100.0");
    assert_eq!(to_fixed_1(-100.0), "-100.0");
}

/// A saving of exactly 12.25 % is reachable: 351 bytes of 400.
#[test]
fn a_saving_of_a_tie_is_rounded_as_main_rounds_it() {
    let source = "x".repeat(400);
    let result = "x".repeat(351);
    assert_eq!(note(&source, &result), "400 B → 351 B (12.3% savings)");
}
