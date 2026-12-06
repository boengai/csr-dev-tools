//! The splash and icon placement and the safe-zone circle, by hand and against `main`.

use super::*;

fn near(rect: Rect, x: f64, y: f64, width: f64, height: f64) {
    for (got, want) in [
        (rect.x, x),
        (rect.y, y),
        (rect.width, width),
        (rect.height, height),
    ] {
        assert!((got - want).abs() < 1e-9, "{rect:?}");
    }
}

#[test]
fn a_square_image_fills_half_the_nearer_edge_and_is_centred() {
    // 1290 x 2796 at 50%: the width is the nearer edge.
    let rect = splash_rect((1290, 2796), (512, 512), 0.5).unwrap();
    near(rect, 322.5, 1075.5, 645.0, 645.0);
}

#[test]
fn a_wide_image_is_fitted_by_its_width_and_a_tall_one_by_its_height() {
    near(
        splash_rect((1000, 1000), (400, 100), 1.0).unwrap(),
        0.0,
        375.0,
        1000.0,
        250.0,
    );
    near(
        splash_rect((1000, 1000), (100, 400), 1.0).unwrap(),
        375.0,
        0.0,
        250.0,
        1000.0,
    );
}

#[test]
fn an_image_is_enlarged_to_fit_as_main_does() {
    near(
        splash_rect((200, 200), (10, 10), 0.5).unwrap(),
        50.0,
        50.0,
        100.0,
        100.0,
    );
}

#[test]
fn a_maskable_icon_keeps_the_image_in_the_safe_zone() {
    near(
        icon_rect(512, (512, 512), true, 1.0).unwrap(),
        51.2,
        51.2,
        409.6,
        409.6,
    );
    near(
        icon_rect(512, (512, 512), false, 1.0).unwrap(),
        0.0,
        0.0,
        512.0,
        512.0,
    );
    near(
        icon_rect(192, (96, 96), true, 0.5).unwrap(),
        57.6,
        57.6,
        76.8,
        76.8,
    );
}

#[test]
fn an_image_with_no_size_has_no_place() {
    assert_eq!(splash_rect((100, 100), (0, 10), 0.5), None);
    assert_eq!(splash_rect((100, 100), (10, 0), 0.5), None);
    assert_eq!(icon_rect(48, (0, 0), false, 0.5), None);
    assert_eq!(icon_rect(48, (0, 10), true, 0.5), None);
    assert_eq!(icon_rect(48, (10, 0), true, 0.5), None);
}

#[test]
fn the_scale_is_the_text_as_a_percent() {
    assert!((image_scale("50") - 0.5).abs() < f64::EPSILON);
    assert!((image_scale(" 100 ") - 1.0).abs() < f64::EPSILON);
    assert!((image_scale("5") - 0.05).abs() < f64::EPSILON);
    assert!(image_scale("").abs() < f64::EPSILON);
    assert!(image_scale("-").is_nan());
    assert!(image_scale("abc").is_nan());
    assert!(image_scale("inf").is_nan());
    assert!(image_scale("NaN").is_nan());
}

#[test]
fn a_light_background_has_a_dark_circle_and_a_dark_one_a_light_circle() {
    assert_eq!(safe_zone_border("#ffffff"), "rgba(0,0,0,0.5)");
    assert_eq!(safe_zone_border("#000000"), "rgba(255,255,255,0.6)");
    // Luminance 0.299 * 255 / 255 is under half; green's 0.587 is over.
    assert_eq!(safe_zone_border("#ff0000"), "rgba(255,255,255,0.6)");
    assert_eq!(safe_zone_border("#00ff00"), "rgba(0,0,0,0.5)");
    assert_eq!(safe_zone_border("#0000ff"), "rgba(255,255,255,0.6)");
}

/// 0.299 * 1 + 0.587 * 173 + 0.114 * 225 is exactly 127.5 of 255: half is not over half.
#[test]
fn a_luminance_of_exactly_half_is_light() {
    assert_eq!(safe_zone_border("#01ade1"), "rgba(255,255,255,0.6)");
}

#[test]
fn a_colour_that_is_not_hex_is_light_on_main() {
    assert_eq!(safe_zone_border("white"), "rgba(255,255,255,0.6)");
    assert_eq!(safe_zone_border("#fff"), "rgba(255,255,255,0.6)");
    assert_eq!(safe_zone_border(""), "rgba(255,255,255,0.6)");
}
