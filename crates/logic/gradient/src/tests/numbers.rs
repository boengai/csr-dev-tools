//! What the generator does with numbers that `main` does not clamp until it
//! writes them, and with stops that tie.

use super::*;

#[test]
fn a_nan_angle_stays_a_nan_as_math_min_keeps_it() {
    assert_eq!(
        gradient_css(GradientType::Linear, f64::NAN, &black_white()),
        "linear-gradient(NaNdeg, #000 0%, #fff 100%)"
    );
}

#[test]
fn a_nan_position_stays_a_nan() {
    let list = stops(&[("#000", f64::NAN)]);
    assert_eq!(
        gradient_css(GradientType::Linear, 1.0, &list),
        "linear-gradient(1deg, #000 NaN%)"
    );
}

#[test]
fn infinity_is_held_at_the_ends() {
    let list = stops(&[("#000", f64::NEG_INFINITY), ("#fff", f64::INFINITY)]);
    assert_eq!(
        gradient_css(GradientType::Linear, f64::INFINITY, &list),
        "linear-gradient(360deg, #000 0%, #fff 100%)"
    );
    assert_eq!(
        gradient_css(GradientType::Linear, f64::NEG_INFINITY, &list),
        "linear-gradient(0deg, #000 0%, #fff 100%)"
    );
}

#[test]
fn fractions_are_written_as_javascript_writes_them() {
    let list = stops(&[("#000", 0.1 + 0.2), ("#fff", 1e-7)]);
    assert_eq!(
        gradient_css(GradientType::Linear, 12.5, &list),
        "linear-gradient(12.5deg, #fff 1e-7%, #000 0.30000000000000004%)"
    );
}

#[test]
fn minus_zero_is_written_as_zero() {
    let list = stops(&[("#000", -0.0)]);
    assert_eq!(
        gradient_css(GradientType::Linear, -0.0, &list),
        "linear-gradient(0deg, #000 0%)"
    );
}

#[test]
fn stops_at_the_same_position_keep_the_order_they_were_given() {
    let list = stops(&[
        ("#aaa", 50.0),
        ("#bbb", 10.0),
        ("#ccc", 50.0),
        ("#ddd", 10.0),
    ]);
    assert_eq!(
        gradient_css(GradientType::Radial, 0.0, &list),
        "radial-gradient(circle, #bbb 10%, #ddd 10%, #aaa 50%, #ccc 50%)"
    );
}

#[test]
fn positions_are_sorted_before_they_are_held_so_the_held_ones_keep_their_order() {
    let list = stops(&[
        ("#aaa", 200.0),
        ("#bbb", 150.0),
        ("#ccc", -5.0),
        ("#ddd", -9.0),
    ]);
    assert_eq!(
        gradient_css(GradientType::Linear, 0.0, &list),
        "linear-gradient(0deg, #ddd 0%, #ccc 0%, #bbb 100%, #aaa 100%)"
    );
}

#[test]
fn a_nan_position_does_not_panic_the_sort() {
    let list = stops(&[
        ("#aaa", 50.0),
        ("#bbb", f64::NAN),
        ("#ccc", 10.0),
        ("#ddd", f64::NAN),
    ]);
    let css = gradient_css(GradientType::Linear, 0.0, &list);
    assert_eq!(css.matches("NaN%").count(), 2);
    assert_eq!(css.matches('#').count(), 4);
}
