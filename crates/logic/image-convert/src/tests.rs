use super::*;

#[test]
fn the_formats_are_offered_in_main_s_order_with_main_s_names() {
    let shown: Vec<_> = FORMATS
        .iter()
        .map(|format| (format.mime_type, format.label, format.extension))
        .collect();
    assert_eq!(
        shown,
        [
            ("image/png", "PNG", "png"),
            ("image/jpeg", "JPEG", "jpg"),
            ("image/webp", "WebP", "webp"),
            ("image/gif", "GIF", "gif"),
            ("image/bmp", "BMP", "bmp"),
            ("image/avif", "AVIF", "avif"),
        ]
    );
}

#[test]
fn avif_jpeg_and_webp_are_the_lossy_formats() {
    for format in FORMATS {
        let expected = ["image/avif", "image/jpeg", "image/webp"].contains(&format.mime_type);
        assert_eq!(format.lossy, expected, "{}", format.mime_type);
        assert_eq!(is_lossy(format.mime_type), expected, "{}", format.mime_type);
    }
    assert!(!is_lossy("image/tiff"));
    assert!(!is_lossy(""));
}

#[test]
fn a_type_is_found_by_its_whole_name() {
    assert_eq!(format_of("image/webp").map(|f| f.label), Some("WebP"));
    assert_eq!(format_of("image/WEBP"), None);
    assert_eq!(format_of("webp"), None);
}

#[test]
fn the_control_starts_at_webp_and_80_percent() {
    assert_eq!(INITIAL_FORMAT, "image/webp");
    assert_eq!(INITIAL_QUALITY, "0.8");
    assert!(
        quality_options()
            .iter()
            .any(|(value, _)| value == INITIAL_QUALITY)
    );
    assert!(format_of(INITIAL_FORMAT).is_some());
}

#[test]
fn the_quality_options_run_from_5_to_100_percent_by_5() {
    let options = quality_options();
    assert_eq!(options.len(), 20);
    assert_eq!(options[0], ("0.05".to_owned(), "5% Qual.".to_owned()));
    assert_eq!(options[1], ("0.1".to_owned(), "10% Qual.".to_owned()));
    assert_eq!(options[15], ("0.8".to_owned(), "80% Qual.".to_owned()));
    assert_eq!(options[19], ("1".to_owned(), "100% Qual.".to_owned()));
}

#[test]
fn an_option_s_value_is_read_back_as_the_number_it_was_made_from() {
    for (step, (value, _)) in quality_options().iter().enumerate() {
        let percent = f64::from(u32::try_from(step).unwrap() + 1) * 5.0;
        assert_eq!(quality_number(value).to_bits(), (percent / 100.0).to_bits());
    }
    assert_eq!(quality_number("").to_bits(), 0.0_f64.to_bits());
    assert!(quality_number("high").is_nan());
}

#[test]
fn only_a_file_that_is_not_already_in_a_lossless_target_is_encoded() {
    assert!(!needs_encoding("image/png", "image/png"));
    assert!(!needs_encoding("image/gif", "image/gif"));
    assert!(!needs_encoding("image/bmp", "image/bmp"));
    assert!(needs_encoding("image/jpeg", "image/png"));
    assert!(needs_encoding("", "image/png"));
    // A lossy target is always re-encoded, to apply the quality.
    assert!(needs_encoding("image/jpeg", "image/jpeg"));
    assert!(needs_encoding("image/webp", "image/webp"));
    assert!(needs_encoding("image/avif", "image/avif"));
}

#[test]
fn a_name_is_main_s_with_the_time_and_the_extension() {
    assert_eq!(
        output_name("photo.jpg", "webp", 1_800_000_000_000),
        "csr-dev-tools_photo_1800000000000.webp"
    );
    assert_eq!(
        output_name("photo.png", "jpg", 7),
        "csr-dev-tools_photo_7.jpg"
    );
}

#[test]
fn a_character_that_is_not_safe_is_an_underscore() {
    assert_eq!(
        output_name("my photo!@#.png", "png", 1),
        "csr-dev-tools_my_photo____1.png"
    );
    assert_eq!(
        output_name("a-b_c9.png", "png", 1),
        "csr-dev-tools_a-b_c9_1.png"
    );
}

#[test]
fn the_dots_of_a_stem_are_underscores_and_the_last_part_is_dropped() {
    assert_eq!(
        output_name("archive.tar.gz", "png", 1),
        "csr-dev-tools_archive_tar_1.png"
    );
    assert_eq!(
        output_name("a..b.png", "png", 1),
        "csr-dev-tools_a__b_1.png"
    );
    assert_eq!(output_name("photo.", "png", 1), "csr-dev-tools_photo_1.png");
    assert_eq!(output_name(".png", "png", 1), "csr-dev-tools__1.png");
}

#[test]
fn a_name_with_no_dot_has_no_stem() {
    assert_eq!(output_name("photo", "png", 1), "csr-dev-tools__1.png");
    assert_eq!(output_name("", "png", 1), "csr-dev-tools__1.png");
}

#[test]
fn a_character_outside_the_basic_plane_is_two_underscores_as_in_javascript() {
    assert_eq!(output_name("😀.png", "png", 1), "csr-dev-tools____1.png");
    assert_eq!(output_name("é.png", "png", 1), "csr-dev-tools___1.png");
    assert_eq!(output_name("日本.png", "png", 1), "csr-dev-tools____1.png");
}
