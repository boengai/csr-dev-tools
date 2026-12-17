use super::*;

#[test]
fn calculates_height_from_known_width_and_16_9_ratio() {
    assert_eq!(
        calculate_dimension(1920.0, 16.0, 9.0, Dimension::Height),
        1080.0
    );
}

#[test]
fn calculates_width_from_known_height_and_16_9_ratio() {
    assert_eq!(
        calculate_dimension(1080.0, 16.0, 9.0, Dimension::Width),
        1920.0
    );
}

#[test]
fn calculates_height_from_known_width_and_4_3_ratio() {
    assert_eq!(
        calculate_dimension(800.0, 4.0, 3.0, Dimension::Height),
        600.0
    );
}

#[test]
fn calculates_width_from_known_height_and_1_1_ratio() {
    assert_eq!(
        calculate_dimension(500.0, 1.0, 1.0, Dimension::Width),
        500.0
    );
}

#[test]
fn returns_0_for_zero_known_value() {
    assert_eq!(calculate_dimension(0.0, 16.0, 9.0, Dimension::Height), 0.0);
}

#[test]
fn returns_0_for_zero_ratio_w() {
    assert_eq!(
        calculate_dimension(1920.0, 0.0, 9.0, Dimension::Height),
        0.0
    );
}

#[test]
fn returns_0_for_zero_ratio_h() {
    assert_eq!(
        calculate_dimension(1920.0, 16.0, 0.0, Dimension::Height),
        0.0
    );
}

#[test]
fn returns_0_for_negative_known_value() {
    assert_eq!(
        calculate_dimension(-1920.0, 16.0, 9.0, Dimension::Height),
        0.0
    );
}
