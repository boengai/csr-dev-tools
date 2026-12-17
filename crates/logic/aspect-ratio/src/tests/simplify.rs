use super::*;

fn simplified(width: f64, height: f64) -> String {
    simplify_ratio(width, height).unwrap()
}

#[test]
fn simplifies_1920x1080_to_16_9() {
    assert_eq!(simplified(1920.0, 1080.0), "16:9");
}

#[test]
fn simplifies_800x600_to_4_3() {
    assert_eq!(simplified(800.0, 600.0), "4:3");
}

#[test]
fn simplifies_1000x1000_to_1_1() {
    assert_eq!(simplified(1000.0, 1000.0), "1:1");
}

#[test]
fn handles_prime_dimensions_like_1921x1081() {
    assert_eq!(simplified(1921.0, 1081.0), "1921:1081");
}

#[test]
fn returns_empty_string_for_zero_width() {
    assert_eq!(simplified(0.0, 1080.0), "");
}

#[test]
fn returns_empty_string_for_zero_height() {
    assert_eq!(simplified(1920.0, 0.0), "");
}

#[test]
fn returns_empty_string_for_negative_width() {
    assert_eq!(simplified(-1920.0, 1080.0), "");
}

#[test]
fn returns_empty_string_for_negative_height() {
    assert_eq!(simplified(1920.0, -1080.0), "");
}

#[test]
fn simplifies_2560x1080_to_64_27_the_ultrawide() {
    assert_eq!(simplified(2560.0, 1080.0), "64:27");
}

#[test]
fn rounds_non_integer_dimensions_before_simplifying() {
    assert_eq!(simplified(1920.4, 1080.2), "16:9");
}

#[test]
fn returns_empty_string_when_height_rounds_to_zero() {
    assert_eq!(simplified(100.0, 0.3), "");
}

#[test]
fn returns_empty_string_when_width_rounds_to_zero() {
    assert_eq!(simplified(0.3, 100.0), "");
}

#[test]
fn a_half_rounds_up() {
    assert_eq!(simplified(2.5, 1.0), "3:1");
    assert_eq!(simplified(0.5, 1.0), "1:1");
}

/// V8 runs out of stack on `main`'s recursion for these.
#[test]
fn an_infinite_or_nan_dimension_exceeds_the_call_stack() {
    for (width, height) in [
        (f64::INFINITY, 1080.0),
        (1920.0, f64::INFINITY),
        (f64::INFINITY, f64::INFINITY),
        (f64::NAN, 1080.0),
        (1920.0, f64::NAN),
    ] {
        assert_eq!(
            simplify_ratio(width, height),
            Err(Error::CallStackExceeded),
            "{width} {height}"
        );
    }
}
