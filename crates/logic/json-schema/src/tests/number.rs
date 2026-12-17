//! `Number::toString`, as Node writes each of these.

use crate::number::js_number;

#[test]
fn numbers_are_written_as_javascript_writes_them() {
    let cases: &[(f64, &str)] = &[
        (0.0, "0"),
        (-0.0, "0"),
        (1.0, "1"),
        (-1.0, "-1"),
        (1.5, "1.5"),
        (-2.25, "-2.25"),
        (0.1, "0.1"),
        (100.0, "100"),
        (123.0, "123"),
        (10.0, "10"),
        (0.5, "0.5"),
        (0.001, "0.001"),
        (1_234_567_890.123, "1234567890.123"),
        (4_294_967_295.0, "4294967295"),
        (0.300_000_000_000_000_04, "0.30000000000000004"),
        (1e20, "100000000000000000000"),
        (1e21, "1e+21"),
        (1.5e21, "1.5e+21"),
        (123_456_789_012_345_680_000.0, "123456789012345680000"),
        (12_345_678_901_234_567_890.0, "12345678901234567000"),
        (9_007_199_254_740_993.0, "9007199254740992"),
        (1e300, "1e+300"),
        (1.797_693_134_862_315_7e308, "1.7976931348623157e+308"),
        (0.000_001, "0.000001"),
        (0.000_001_234, "0.000001234"),
        (0.000_025, "0.000025"),
        (1e-7, "1e-7"),
        (1.5e-7, "1.5e-7"),
        (-1e-7, "-1e-7"),
        (5e-324, "5e-324"),
        (2.5e-5, "0.000025"),
    ];
    for &(value, text) in cases {
        assert_eq!(js_number(value), text, "{value:e}");
    }
}

/// `JSON.stringify` writes `null` for a number that is not finite.
#[test]
fn a_number_that_is_not_finite_is_null() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(js_number(value), "null");
    }
}

/// Halfway between two digit strings of one length: JavaScript takes the even
/// one, Rust the upper. Read from text, since a literal of this many digits is
/// more than a double holds.
#[test]
fn a_value_halfway_between_two_strings_takes_the_even_one() {
    for (text, wanted) in [
        ("100000000000000.125", "100000000000000.12"),
        ("100000000000000.375", "100000000000000.38"),
        ("562949953421312.5", "562949953421312.5"),
        ("2251799813685248.5", "2251799813685248.5"),
        ("4503599627370495.5", "4503599627370495.5"),
    ] {
        assert_eq!(js_number(text.parse().unwrap()), wanted, "{text}");
    }
}
