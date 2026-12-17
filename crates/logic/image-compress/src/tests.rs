use super::*;

#[test]
fn an_image_is_drawn_up_to_the_limit_and_refused_above_it() {
    assert!(within_limit(1, 1));
    assert!(within_limit(8192, 8192));
    assert!(within_limit(1 << 13, 1 << 13));
    assert!(!within_limit(8193, 8192));
    assert!(!within_limit(65535, 65535), "a decompression bomb");
    assert!(
        !within_limit(u32::MAX, u32::MAX),
        "the product overflows u32"
    );
}

#[test]
fn the_limit_is_main_s_source_pixel_limit() {
    assert_eq!(MAX_PIXELS, 67_108_864);
}

#[test]
fn the_control_starts_at_80_between_1_and_100() {
    assert_eq!(INITIAL_QUALITY.to_bits(), 80.0_f64.to_bits());
    assert_eq!(MIN_QUALITY.to_bits(), 1.0_f64.to_bits());
    assert_eq!(MAX_QUALITY.to_bits(), 100.0_f64.to_bits());
}

#[test]
fn the_text_of_the_control_is_read_as_number_reads_it() {
    assert_eq!(quality_from_text("80").to_bits(), 80.0_f64.to_bits());
    assert_eq!(quality_from_text("-5").to_bits(), (-5.0_f64).to_bits());
    assert_eq!(quality_from_text("250").to_bits(), 250.0_f64.to_bits());
    assert_eq!(quality_from_text("").to_bits(), 0.0_f64.to_bits());
    assert_eq!(quality_from_text("  ").to_bits(), 0.0_f64.to_bits());
    assert!(quality_from_text("-").is_nan());
    assert!(quality_from_text("abc").is_nan());
}

#[test]
fn the_quality_is_written_as_javascript_writes_it() {
    assert_eq!(quality_text(80.0), "80");
    assert_eq!(quality_text(0.0), "0");
    assert_eq!(quality_text(-5.0), "-5");
    assert_eq!(quality_text(f64::NAN), "NaN");
}

#[test]
fn the_encoder_is_given_a_hundredth_of_the_quality() {
    assert_eq!(encoder_quality(80.0).to_bits(), 0.8_f64.to_bits());
    assert_eq!(encoder_quality(1.0).to_bits(), 0.01_f64.to_bits());
    assert_eq!(encoder_quality(100.0).to_bits(), 1.0_f64.to_bits());
    assert!(encoder_quality(f64::NAN).is_nan());
}

#[test]
fn a_result_that_is_smaller_says_by_how_much() {
    assert_eq!(percent_smaller(1000, 500), Some(50));
    assert_eq!(percent_smaller(1000, 999), None, "0.1% rounds to nothing");
    assert_eq!(percent_smaller(1000, 995), Some(1), "a tie rounds up");
    assert_eq!(percent_smaller(1000, 0), Some(100));
}

#[test]
fn a_result_that_is_not_smaller_is_no_reduction() {
    assert_eq!(percent_smaller(1000, 1000), None);
    assert_eq!(percent_smaller(1000, 1500), None);
    assert_eq!(percent_smaller(1000, 996), None, "0.4% rounds to 0");
}

#[test]
fn a_source_of_no_size_has_no_reduction() {
    assert_eq!(percent_smaller(0, 0), None, "0 / 0 is NaN");
    assert_eq!(percent_smaller(0, 10), None);
}

#[test]
fn the_download_is_named_after_the_source_and_the_type_of_the_result() {
    assert_eq!(
        download_name("photo.jpg", "image/jpeg"),
        "compressed-photo.jpg"
    );
    assert_eq!(
        download_name("photo.webp", "image/webp"),
        "compressed-photo.webp"
    );
}

#[test]
fn a_result_that_is_not_webp_is_named_jpg() {
    assert_eq!(
        download_name("photo.webp", "image/png"),
        "compressed-photo.jpg"
    );
    assert_eq!(download_name("photo.webp", ""), "compressed-photo.jpg");
}

#[test]
fn only_the_last_extension_is_dropped() {
    assert_eq!(
        download_name("a.b.c.jpg", "image/jpeg"),
        "compressed-a.b.c.jpg"
    );
    assert_eq!(
        download_name("archive.tar.gz", "image/jpeg"),
        "compressed-archive.tar.jpg"
    );
}

#[test]
fn a_name_with_no_extension_is_kept_whole() {
    assert_eq!(download_name("photo", "image/jpeg"), "compressed-photo.jpg");
    assert_eq!(
        download_name("photo.", "image/jpeg"),
        "compressed-photo..jpg"
    );
    assert_eq!(download_name("a.b.", "image/jpeg"), "compressed-a.b..jpg");
    assert_eq!(download_name("", "image/jpeg"), "compressed-.jpg");
}

#[test]
fn a_name_that_is_only_an_extension_loses_it() {
    assert_eq!(download_name(".jpg", "image/jpeg"), "compressed-.jpg");
}

#[test]
fn a_name_in_other_scripts_is_kept() {
    assert_eq!(
        download_name("café.jpeg", "image/jpeg"),
        "compressed-café.jpg"
    );
    assert_eq!(
        download_name("写真.JPG", "image/jpeg"),
        "compressed-写真.jpg"
    );
}
