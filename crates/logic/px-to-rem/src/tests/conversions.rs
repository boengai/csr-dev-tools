use super::*;

#[test]
fn should_convert_16px_to_1rem_with_base_16() {
    assert_eq!(px_to_rem(16.0, 16.0), 1.0);
}

#[test]
fn should_convert_32px_to_2rem_with_base_16() {
    assert_eq!(px_to_rem(32.0, 16.0), 2.0);
}

#[test]
fn should_convert_8px_to_half_a_rem_with_base_16() {
    assert_eq!(px_to_rem(8.0, 16.0), 0.5);
}

#[test]
fn should_convert_20px_to_1rem_with_base_20() {
    assert_eq!(px_to_rem(20.0, 20.0), 1.0);
}

#[test]
fn should_convert_10px_to_1rem_with_base_10() {
    assert_eq!(px_to_rem(10.0, 10.0), 1.0);
}

#[test]
fn should_convert_12_5px_to_0_78125rem_with_base_16() {
    assert_eq!(px_to_rem(12.5, 16.0), 0.781_25);
}

#[test]
fn should_convert_1px_to_0_0625rem_with_base_16() {
    assert_eq!(px_to_rem(1.0, 16.0), 0.0625);
}

#[test]
fn should_convert_0px_to_0rem() {
    assert_eq!(px_to_rem(0.0, 16.0), 0.0);
}

#[test]
fn should_convert_minus_16px_to_minus_1rem_with_base_16() {
    assert_eq!(px_to_rem(-16.0, 16.0), -1.0);
}

#[test]
fn should_convert_1000px_to_62_5rem_with_base_16() {
    assert_eq!(px_to_rem(1000.0, 16.0), 62.5);
}

#[test]
fn should_convert_1rem_to_16px_with_base_16() {
    assert_eq!(rem_to_px(1.0, 16.0), 16.0);
}

#[test]
fn should_convert_2rem_to_32px_with_base_16() {
    assert_eq!(rem_to_px(2.0, 16.0), 32.0);
}

#[test]
fn should_convert_half_a_rem_to_8px_with_base_16() {
    assert_eq!(rem_to_px(0.5, 16.0), 8.0);
}

#[test]
fn should_convert_1rem_to_20px_with_base_20() {
    assert_eq!(rem_to_px(1.0, 20.0), 20.0);
}

#[test]
fn should_convert_1rem_to_10px_with_base_10() {
    assert_eq!(rem_to_px(1.0, 10.0), 10.0);
}

#[test]
fn should_convert_0_75rem_to_12px_with_base_16() {
    assert_eq!(rem_to_px(0.75, 16.0), 12.0);
}

#[test]
fn should_convert_1_5rem_to_24px_with_base_16() {
    assert_eq!(rem_to_px(1.5, 16.0), 24.0);
}

#[test]
fn should_convert_0rem_to_0px() {
    assert_eq!(rem_to_px(0.0, 16.0), 0.0);
}

#[test]
fn should_convert_minus_1rem_to_minus_16px_with_base_16() {
    assert_eq!(rem_to_px(-1.0, 16.0), -16.0);
}

#[test]
fn should_convert_100rem_to_1600px_with_base_16() {
    assert_eq!(rem_to_px(100.0, 16.0), 1600.0);
}

/// A conversion is rounded to 6 places, so a third of a rem is not the float
/// nearest a third.
#[test]
fn a_conversion_is_rounded_to_six_places() {
    assert_eq!(px_to_rem(1.0, 3.0), 0.333_333);
    assert_eq!(px_to_rem(2.0, 3.0), 0.666_667);
    assert_eq!(rem_to_px(0.000_000_4, 1.0), 0.0);
}
