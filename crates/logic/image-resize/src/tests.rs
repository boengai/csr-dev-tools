use super::*;

#[test]
fn the_modes_are_main_s_with_main_s_labels() {
    let shown: Vec<_> = MODES
        .iter()
        .map(|mode| (mode.value(), mode.label()))
        .collect();
    assert_eq!(
        shown,
        [
            ("fit", "Fit within"),
            ("cover", "Exact — crop to fill"),
            ("stretch", "Exact — stretch")
        ]
    );
    assert_eq!(INITIAL_MODE, Mode::Fit);
    assert_eq!(INITIAL_QUALITY, "0.9");
    assert_eq!(ORIGINAL_LABEL, "Keep original format");
}

#[test]
fn a_mode_is_found_by_its_value() {
    for mode in MODES {
        assert_eq!(Mode::from_value(mode.value()), Some(mode));
    }
    assert_eq!(Mode::from_value("Fit"), None);
    assert_eq!(Mode::from_value(""), None);
}

#[test]
fn the_boxes_are_labelled_by_what_the_mode_asks_of_them() {
    assert_eq!(Mode::Fit.width_label(), "Max width");
    assert_eq!(Mode::Fit.height_label(), "Max height");
    for mode in [Mode::Cover, Mode::Stretch] {
        assert_eq!(mode.width_label(), "Width");
        assert_eq!(mode.height_label(), "Height");
    }
}

#[test]
fn each_mode_says_what_it_does() {
    assert!(
        Mode::Fit
            .hint()
            .starts_with("Each image shrinks to fit within the box")
    );
    assert!(
        Mode::Cover
            .hint()
            .contains("the overflow is cropped from the centre")
    );
    assert!(Mode::Stretch.hint().contains("which distorts them"));
}

#[test]
fn a_fit_needs_one_side_and_an_exact_size_both() {
    assert!(!is_ready(Mode::Fit, None, None));
    assert!(is_ready(Mode::Fit, Some(1.0), None));
    assert!(is_ready(Mode::Fit, None, Some(1.0)));
    for mode in [Mode::Cover, Mode::Stretch] {
        assert!(!is_ready(mode, None, None));
        assert!(!is_ready(mode, Some(1.0), None));
        assert!(!is_ready(mode, None, Some(1.0)));
        assert!(is_ready(mode, Some(1.0), Some(1.0)));
    }
}

#[test]
fn quality_is_live_for_original_and_the_lossy_formats() {
    assert!(shows_quality(ORIGINAL));
    for lossy in ["image/jpeg", "image/webp", "image/avif"] {
        assert!(shows_quality(lossy), "{lossy}");
    }
    for lossless in ["image/png", "image/gif", "image/bmp", "image/tiff", ""] {
        assert!(!shows_quality(lossless), "{lossless}");
    }
}

#[test]
fn the_quality_note_is_main_s() {
    assert_eq!(
        quality_note(ORIGINAL).as_deref(),
        Some("Quality applies to JPEG, WebP, and AVIF images; other formats are lossless.")
    );
    assert_eq!(quality_note("image/webp"), None);
    assert_eq!(
        quality_note("image/png").as_deref(),
        Some("PNG is lossless, so it has no quality setting. Choose JPEG or WebP to set quality.")
    );
    assert_eq!(
        quality_note("image/bmp").as_deref(),
        Some("BMP is lossless, so it has no quality setting. Choose JPEG or WebP to set quality.")
    );
}

#[test]
fn a_lossy_file_takes_the_quality_and_a_lossless_one_takes_one() {
    assert_eq!(
        quality_for("image/jpeg", "0.9").to_bits(),
        0.9_f64.to_bits()
    );
    assert_eq!(
        quality_for("image/webp", "0.05").to_bits(),
        0.05_f64.to_bits()
    );
    assert!(quality_for("image/avif", "x").is_nan());
    assert_eq!(quality_for("image/png", "0.3").to_bits(), 1.0_f64.to_bits());
    assert_eq!(quality_for("image/gif", "0.3").to_bits(), 1.0_f64.to_bits());
}

#[test]
fn keeping_the_original_falls_back_to_png_for_what_the_browser_does_not_write() {
    let writes = ["image/png", "image/jpeg"];
    assert_eq!(
        resolve_format(ORIGINAL, "image/jpeg", &writes),
        "image/jpeg"
    );
    assert_eq!(resolve_format(ORIGINAL, "image/webp", &writes), "image/png");
    assert_eq!(
        resolve_format(ORIGINAL, "image/svg+xml", &writes),
        "image/png"
    );
    assert_eq!(resolve_format(ORIGINAL, "", &writes), "image/png");
    assert_eq!(
        resolve_format("image/webp", "image/png", &writes),
        "image/webp"
    );
}

#[test]
fn a_fit_never_enlarges() {
    let made = layout(Mode::Fit, (50, 50), Some(200.0), Some(150.0));
    assert_eq!(made.map(|layout| layout.canvas), Ok((50, 50)));
}

#[test]
fn a_fit_shrinks_to_the_tighter_side() {
    let made = layout(Mode::Fit, (400, 200), Some(200.0), Some(150.0));
    assert_eq!(made.map(|layout| layout.canvas), Ok((200, 100)));
    let made = layout(Mode::Fit, (100, 300), Some(200.0), Some(150.0));
    assert_eq!(made.map(|layout| layout.canvas), Ok((50, 150)));
}

#[test]
fn a_cover_crops_the_longer_axis_from_the_centre() {
    let made = layout(Mode::Cover, (400, 200), Some(150.0), Some(150.0)).unwrap();
    assert_eq!(made.canvas, (150, 150));
    assert_eq!(
        (
            made.source.x,
            made.source.y,
            made.source.width,
            made.source.height
        ),
        (100.0, 0.0, 200.0, 200.0)
    );
    let made = layout(Mode::Cover, (100, 300), Some(150.0), Some(150.0)).unwrap();
    assert_eq!(
        (
            made.source.x,
            made.source.y,
            made.source.width,
            made.source.height
        ),
        (0.0, 100.0, 100.0, 100.0)
    );
}

#[test]
fn a_stretch_draws_the_whole_image() {
    let made = layout(Mode::Stretch, (400, 200), Some(64.0), Some(32.0)).unwrap();
    assert_eq!(made.canvas, (64, 32));
    assert_eq!(
        (
            made.source.x,
            made.source.y,
            made.source.width,
            made.source.height
        ),
        (0.0, 0.0, 400.0, 200.0)
    );
}

#[test]
fn a_canvas_of_more_than_two_to_the_26_pixels_is_refused() {
    let at_the_limit = layout(Mode::Stretch, (10, 10), Some(8192.0), Some(8192.0));
    assert_eq!(at_the_limit.map(|layout| layout.canvas), Ok((8192, 8192)));
    for (width, height) in [
        (8193.0, 8192.0),
        (1e10, 1.0),
        (1.0, 1e21),
        (f64::INFINITY, 1.0),
    ] {
        let made = layout(Mode::Stretch, (10, 10), Some(width), Some(height));
        assert_eq!(
            made.map(|layout| layout.canvas),
            Err(TOO_LARGE),
            "{width} by {height}"
        );
    }
}

#[test]
fn a_box_with_no_aspect_ratio_is_main_s_error() {
    let made = layout(Mode::Cover, (100, 100), Some(1.0), Some(1e17));
    assert_eq!(made.map(|layout| layout.canvas), Err(ASPECT_RATIO));
}

#[test]
fn a_box_one_pixel_short_of_a_whole_is_refused_and_so_is_one_with_no_size() {
    for side in [0.5, 0.0, -3.0, f64::NAN, f64::NEG_INFINITY] {
        let made = layout(Mode::Stretch, (10, 10), Some(side), Some(5.0));
        assert_eq!(made.map(|layout| layout.canvas), Err(TOO_LARGE), "{side}");
    }
    let made = layout(
        Mode::Stretch,
        (10, 10),
        Some(1.0),
        Some(f64::from(u32::MAX)),
    );
    assert_eq!(made.map(|layout| layout.canvas), Err(TOO_LARGE));
}

#[test]
fn the_aspect_ratio_is_refused_below_epsilon_and_not_at_it() {
    // 1 / 2^52 is exactly EPSILON: `main` refuses only a smaller one.
    let at = layout(
        Mode::Cover,
        (100, 100),
        Some(1.0),
        Some(4_503_599_627_370_496.0),
    );
    assert_eq!(at.map(|layout| layout.canvas), Err(TOO_LARGE));
}

#[test]
fn a_box_of_the_shape_of_the_image_is_not_cropped() {
    // Both are 1:49, and 49 times the box's ratio is a bit under 1, so a
    // crop of the width would not be the whole image.
    let made = layout(Mode::Cover, (1, 49), Some(2.0), Some(98.0)).unwrap();
    let part = made.source;
    assert_eq!(
        (part.x, part.y, part.width, part.height),
        (0.0, 0.0, 1.0, 49.0)
    );
}

#[test]
fn a_fit_of_a_size_that_is_the_images_own_keeps_it() {
    let made = layout(Mode::Fit, (400, 200), Some(400.0), None);
    assert_eq!(made.map(|layout| layout.canvas), Ok((400, 200)));
    let made = layout(Mode::Fit, (400, 200), None, Some(100.0));
    assert_eq!(made.map(|layout| layout.canvas), Ok((200, 100)));
    // Nothing to fit within leaves the image as it is.
    let made = layout(Mode::Fit, (400, 200), None, None);
    assert_eq!(made.map(|layout| layout.canvas), Ok((400, 200)));
}

#[test]
fn javascript_reads_only_decimals_and_whole_radix_numbers() {
    for text in [
        "inf", "Inf", "-inf", "infinity", "nan", "NaN", "INFINITY", "1_0", "1.2.3", "1e5e5", "e",
        "+.", "1e+", "--1", "1 2", "0x", "0b2", "12abc", "-", "+", ".",
    ] {
        assert!(js_number(text).is_nan(), "{text:?}");
    }
    for (text, number) in [
        ("", 0.0),
        (" 7 ", 7.0),
        ("1.", 1.0),
        (".5", 0.5),
        ("1.e2", 100.0),
        ("+1e-1", 0.1),
        ("0x1F", 31.0),
        ("0o17", 15.0),
        ("0B101", 5.0),
    ] {
        assert_eq!(js_number(text).to_bits(), f64::to_bits(number), "{text:?}");
    }
    assert_eq!(js_number("-Infinity"), f64::NEG_INFINITY);
    assert_eq!(js_number("+Infinity"), f64::INFINITY);
}

#[test]
fn a_side_longer_than_a_canvas_can_have_is_refused() {
    let longest = layout(Mode::Stretch, (100, 2), Some(1.0), Some(65_535.0));
    assert_eq!(longest.map(|layout| layout.canvas), Ok((1, 65_535)));
    let longer = layout(Mode::Stretch, (100, 2), Some(1.0), Some(65_536.0));
    assert_eq!(longer.map(|layout| layout.canvas), Err(TOO_LARGE));
    let wide = layout(Mode::Stretch, (100, 2), Some(65_536.0), Some(1.0));
    assert_eq!(wide.map(|layout| layout.canvas), Err(TOO_LARGE));
}
