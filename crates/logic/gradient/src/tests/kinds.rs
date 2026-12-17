use super::*;

#[test]
fn a_kind_is_its_select_value_and_back() {
    assert_eq!(GradientType::Linear.value(), "linear");
    assert_eq!(GradientType::Radial.value(), "radial");
    assert_eq!(
        GradientType::from_value("linear"),
        Some(GradientType::Linear)
    );
    assert_eq!(
        GradientType::from_value("radial"),
        Some(GradientType::Radial)
    );
    assert_eq!(GradientType::from_value("conic"), None);
    assert_eq!(GradientType::from_value(""), None);
}

#[test]
fn the_select_lists_linear_then_radial() {
    let labels = GradientType::ALL.map(GradientType::label);
    assert_eq!(labels, ["Linear", "Radial"]);
    assert_eq!(GradientType::default(), GradientType::Linear);
}

#[test]
fn the_kind_decides_the_css() {
    let gradient = Gradient::of_kind(GradientType::Radial);
    assert_eq!(gradient.kind, GradientType::Radial);
    assert_eq!(
        gradient.declaration(),
        "background: radial-gradient(circle, #667eea 0%, #764ba2 100%);"
    );
}
