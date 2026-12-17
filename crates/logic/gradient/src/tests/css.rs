use super::*;

#[test]
fn should_generate_linear_gradient_with_default_config() {
    let gradient = Gradient::default();
    assert_eq!(
        gradient_css(gradient.kind, DEFAULT_ANGLE, gradient.stops()),
        "linear-gradient(135deg, #667eea 0%, #764ba2 100%)"
    );
    assert_eq!(
        gradient.css(),
        "linear-gradient(135deg, #667eea 0%, #764ba2 100%)"
    );
}

#[test]
fn should_generate_radial_gradient() {
    assert_eq!(
        gradient_css(GradientType::Radial, 0.0, &red_blue()),
        "radial-gradient(circle, #ff0000 0%, #0000ff 100%)"
    );
}

#[test]
fn should_sort_stops_by_position() {
    let list = stops(&[("#0000ff", 100.0), ("#ff0000", 0.0), ("#00ff00", 50.0)]);
    assert_eq!(
        gradient_css(GradientType::Linear, 90.0, &list),
        "linear-gradient(90deg, #ff0000 0%, #00ff00 50%, #0000ff 100%)"
    );
}

#[test]
fn should_handle_single_stop() {
    let list = stops(&[("#ff0000", 50.0)]);
    assert_eq!(
        gradient_css(GradientType::Linear, 0.0, &list),
        "linear-gradient(0deg, #ff0000 50%)"
    );
}

#[test]
fn should_handle_0_degree_angle() {
    assert_eq!(
        gradient_css(GradientType::Linear, 0.0, &black_white()),
        "linear-gradient(0deg, #000 0%, #fff 100%)"
    );
}

#[test]
fn should_handle_360_degree_angle() {
    assert_eq!(
        gradient_css(GradientType::Linear, 360.0, &black_white()),
        "linear-gradient(360deg, #000 0%, #fff 100%)"
    );
}

#[test]
fn should_ignore_angle_for_radial_gradients() {
    assert_eq!(
        gradient_css(GradientType::Radial, 180.0, &black_white()),
        "radial-gradient(circle, #000 0%, #fff 100%)"
    );
}

#[test]
fn should_return_fallback_gradient_for_empty_stops_linear() {
    assert_eq!(
        gradient_css(GradientType::Linear, 90.0, &[]),
        "linear-gradient(0deg, #000 0%, #fff 100%)"
    );
}

#[test]
fn should_return_fallback_gradient_for_empty_stops_radial() {
    assert_eq!(
        gradient_css(GradientType::Radial, 0.0, &[]),
        "radial-gradient(circle, #000 0%, #fff 100%)"
    );
}

#[test]
fn should_clamp_angle_to_0_360_range() {
    assert_eq!(
        gradient_css(GradientType::Linear, -45.0, &black_white()),
        "linear-gradient(0deg, #000 0%, #fff 100%)"
    );
    assert_eq!(
        gradient_css(GradientType::Linear, 500.0, &black_white()),
        "linear-gradient(360deg, #000 0%, #fff 100%)"
    );
}

#[test]
fn should_clamp_stop_positions_to_0_100_range() {
    let list = stops(&[("#ff0000", -20.0), ("#0000ff", 150.0)]);
    assert_eq!(
        gradient_css(GradientType::Linear, 90.0, &list),
        "linear-gradient(90deg, #ff0000 0%, #0000ff 100%)"
    );
}

#[test]
fn default_gradient_should_have_expected_default_values() {
    let gradient = Gradient::default();
    assert_eq!(gradient.kind, GradientType::Linear);
    assert_eq!(gradient.angle_text(), "135");
    assert_eq!(
        gradient.stops(),
        [
            Stop {
                id: 0,
                color: "#667eea".to_owned(),
                position: 0.0
            },
            Stop {
                id: 1,
                color: "#764ba2".to_owned(),
                position: 100.0
            },
        ]
    );
}
