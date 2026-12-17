//! `Number(x.toFixed(6))`, which Rust's own `{:.6}` agrees with but for a
//! half, where `toFixed` rounds up and Rust to the even one. Each answer here
//! is what Node 24 gave.

use super::*;

#[test]
fn a_number_is_rounded_to_the_nearest_millionth() {
    assert_eq!(round_to_micro(1.0), 1.0);
    assert_eq!(round_to_micro(0.123_456_4), 0.123_456);
    assert_eq!(round_to_micro(0.123_456_6), 0.123_457);
    assert_eq!(round_to_micro(-0.123_456_6), -0.123_457);
    assert_eq!(round_to_micro(123.456_789_4), 123.456_789);
}

/// 1/128 is `0.0078125`, exactly: a half at the 6th place. `toFixed` takes the
/// larger of the two, `0.007813`; the even one, `0.007812`, is Rust's.
#[test]
fn a_half_is_rounded_up() {
    assert_eq!(round_to_micro(1.0 / 128.0), 0.007_813);
    assert_eq!(round_to_micro(3.0 / 128.0), 0.023_438);
    assert_eq!(round_to_micro(5.0 / 128.0), 0.039_063);
    assert_eq!(round_to_micro(129.0 / 128.0), 1.007_813);
    assert_eq!(round_to_micro(100_001.0 / 128.0), 781.257_813);
}

#[test]
fn a_half_is_rounded_away_from_zero_when_it_is_negative() {
    assert_eq!(round_to_micro(-1.0 / 128.0), -0.007_813);
    assert_eq!(round_to_micro(-5.0 / 128.0), -0.039_063);
}

/// A number with fewer places, or a half of another size, is no half at the
/// 6th place.
#[test]
fn a_number_that_is_no_half_at_the_sixth_place_is_left_to_rounding() {
    assert_eq!(round_to_micro(2.0 / 128.0), 0.015_625);
    assert_eq!(round_to_micro(4.0 / 128.0), 0.031_25);
    assert_eq!(round_to_micro(0.5), 0.5);
    assert_eq!(round_to_micro(1.5), 1.5);
    assert_eq!(round_to_micro(0.000_000_5), 0.0);
    assert_eq!(round_to_micro(2.5e-7), 0.0);
}

#[test]
fn a_zero_has_no_sign_as_tofixed_writes_it() {
    assert!(round_to_micro(-0.0).is_sign_positive());
    assert!(round_to_micro(0.0).is_sign_positive());
}

#[test]
fn a_tiny_negative_number_is_negative_zero() {
    let rounded = round_to_micro(-0.000_000_4);
    assert!(rounded == 0.0 && rounded.is_sign_negative());
}

#[test]
fn a_number_that_is_not_finite_or_is_past_1e21_is_given_back() {
    assert!(round_to_micro(f64::NAN).is_nan());
    assert_eq!(round_to_micro(f64::INFINITY), f64::INFINITY);
    assert_eq!(round_to_micro(f64::NEG_INFINITY), f64::NEG_INFINITY);
    assert_eq!(round_to_micro(1e21), 1e21);
    assert_eq!(round_to_micro(-1.5e21), -1.5e21);
    assert_eq!(round_to_micro(1e300), 1e300);
}

/// Just under 1e21 is still rounded, and it is a whole number.
#[test]
fn a_number_just_under_1e21_is_rounded_as_any_other() {
    assert_eq!(
        round_to_micro(123_456_789_012_345_680_000.0),
        123_456_789_012_345_680_000.0
    );
}
