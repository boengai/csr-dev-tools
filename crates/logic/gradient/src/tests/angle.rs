use super::*;

#[test]
fn it_takes_a_number() {
    let mut gradient = Gradient::default();
    gradient.set_angle("90");
    assert_eq!(gradient.angle_text(), "90");
    assert_eq!(
        gradient.css(),
        "linear-gradient(90deg, #667eea 0%, #764ba2 100%)"
    );
}

#[test]
fn an_empty_box_is_zero() {
    let mut gradient = Gradient::default();
    gradient.set_angle("");
    assert_eq!(gradient.angle_text(), "0");
}

#[test]
fn text_that_is_not_a_number_is_dropped() {
    let mut gradient = Gradient::default();
    gradient.set_angle("-");
    gradient.set_angle("abc");
    gradient.set_angle("NaN");
    assert_eq!(gradient.angle_text(), "135");
}

#[test]
fn a_number_outside_the_slider_is_kept_and_only_the_css_holds_it() {
    let mut gradient = Gradient::default();
    gradient.set_angle("500");
    assert_eq!(gradient.angle_text(), "500");
    assert!(gradient.css().starts_with("linear-gradient(360deg,"));
    gradient.set_angle("-45");
    assert_eq!(gradient.angle_text(), "-45");
    assert!(gradient.css().starts_with("linear-gradient(0deg,"));
}
