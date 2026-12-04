//! What the Tool makes of a source and what its row holds.

use super::*;

/// What the row holds as the Tool opens: 256 pixels, level M, black on white.
const OPENING: &str = "256\u{1f}M\u{1f}#000000\u{1f}#ffffff";

fn held(size: &str, level: &str, foreground: &str, background: &str) -> String {
    Picks::encode(&[size, level, foreground, background])
}

/// The PNG and the SVG of a source under what the row holds.
fn made(source: &str, chosen: &str) -> Result<(String, String), String> {
    images(source, chosen)
}

fn svg_of(source: &str, chosen: &str) -> String {
    made(source, chosen).unwrap().1
}

#[test]
fn the_row_opens_on_main_s_defaults() {
    assert_eq!(
        ADJUSTMENTS.len(),
        4,
        "size, error correction, foreground, background"
    );
    assert_eq!(OPENING, held("256", "M", "#000000", "#ffffff"));
}

#[test]
fn a_source_makes_a_png_to_save_and_an_svg_to_copy() {
    let (png, svg) = made("https://example.com", OPENING).unwrap();
    assert!(png.starts_with("data:image/png;base64,"));
    assert_eq!(
        Ok(png.clone()),
        qr_png_data_url("https://example.com", 256, "#000000", "#ffffff", "M")
    );
    assert_eq!(
        Ok(svg.clone()),
        qr_svg_string("https://example.com", 256, "#000000", "#ffffff", "M")
    );
    assert_eq!(
        qr_code("https://example.com", OPENING),
        Ok(TransformerImage::new("QR Code", "qr-code.png", png).with_copy(svg))
    );
}

#[test]
fn the_text_is_encoded_as_typed_blanks_and_all() {
    let plain = svg_of("hello", OPENING);
    assert_ne!(plain, svg_of("hello ", OPENING));
    assert_ne!(plain, svg_of(" hello", OPENING));
}

#[test]
fn each_control_reaches_the_image() {
    let base = svg_of("hello", OPENING);
    for (what, chosen) in [
        ("size", held("512", "M", "#000000", "#ffffff")),
        ("level", held("256", "H", "#000000", "#ffffff")),
        ("foreground", held("256", "M", "#ff0000", "#ffffff")),
        ("background", held("256", "M", "#000000", "#00ff00")),
    ] {
        assert_ne!(base, svg_of("hello", &chosen), "{what}");
    }
    assert!(svg_of("hello", &held("256", "M", "#ff0000", "#00ff00")).contains("fill=\"#ff0000\""));
    assert!(svg_of("hello", &held("256", "M", "#ff0000", "#00ff00")).contains("fill=\"#00ff00\""));
}

#[test]
fn the_png_and_the_svg_both_follow_the_level_and_the_colours() {
    let png = |level: &str, foreground: &str| {
        made("hello", &held("256", level, foreground, "#ffffff"))
            .unwrap()
            .0
    };
    let low = png("L", "#112233");
    assert!(low != png("H", "#112233") && low != png("L", "#445566"));
}

/// The slider holds 128 to 512, and its number box takes any text.
#[test]
fn a_size_is_held_to_what_the_slider_holds() {
    let at = |size: &str| svg_of("hello", &held(size, "M", "#000000", "#ffffff"));
    for small in ["", "-", "0", "1", "127", "abc", "-5", "1.5", " 200"] {
        assert_eq!(at(small), at("128"), "{small:?}");
    }
    for large in ["513", "1000", "99999999999", "4294967295", "4294967296"] {
        assert_eq!(at(large), at("512"), "{large:?}");
    }
    assert_ne!(at("200"), at("128"));
    assert_eq!(size("128"), 128);
    assert_eq!(size("512"), 512);
    assert_eq!(size("300"), 300);
}

#[test]
fn text_over_what_a_code_holds_is_main_s_error() {
    for source in ["x".repeat(8000), "x".repeat(1274)] {
        let error = made(&source, &held("256", "H", "#000000", "#ffffff")).unwrap_err();
        assert_eq!(
            error,
            "Unable to make a QR code from this text \u{2014} it may be too long"
        );
    }
    // The level decides the capacity: 1274 bytes fit at L, and not at H.
    assert!(made(&"x".repeat(1274), &held("256", "L", "#000000", "#ffffff")).is_ok());
}

#[test]
fn text_a_code_cannot_hold_is_never_a_blank_image() {
    assert!(made(&"x".repeat(2954), &held("256", "L", "#000000", "#ffffff")).is_err());
    assert!(made(&"x".repeat(2953), &held("256", "L", "#000000", "#ffffff")).is_ok());
}

#[test]
fn a_level_or_a_colour_that_is_not_one_is_an_error_not_an_image() {
    for chosen in [
        held("256", "X", "#000000", "#ffffff"),
        held("256", "", "#000000", "#ffffff"),
        held("256", "M", "red", "#ffffff"),
        held("256", "M", "#000000", "#fff"),
        held("256", "M", "", ""),
        String::new(),
    ] {
        assert!(made("hello", &chosen).is_err(), "{chosen:?}");
    }
}

/// A colour is written into the SVG's markup, so none that carries markup is.
#[test]
fn a_colour_that_carries_markup_makes_no_image() {
    for hostile in [
        "#000000\"/><script>alert(1)</script>",
        "#000000\" onload=\"alert(1)",
        "#000000'><svg onload=alert(1)>",
        "url(javascript:alert(1))",
        "#00000\u{0}0",
    ] {
        assert!(
            made("hello", &held("256", "M", hostile, "#ffffff")).is_err(),
            "{hostile:?} as the foreground"
        );
        assert!(
            made("hello", &held("256", "M", "#000000", hostile)).is_err(),
            "{hostile:?} as the background"
        );
    }
}

/// The text is bytes in the modules: nothing the user types is in the markup.
#[test]
fn text_with_markup_is_drawn_as_modules_and_never_written_out() {
    for source in [
        "\"><script>alert(1)</script>",
        "<svg onload=alert(1)>",
        "'\"&<>",
        "</svg><rect/>",
    ] {
        let svg = svg_of(source, OPENING);
        assert!(
            !svg.contains("script") && !svg.contains("onload"),
            "{source:?}"
        );
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
        let fixed = svg.matches('<').count();
        assert_eq!(fixed, svg.matches("<rect").count() + 2, "{source:?}");
    }
}

#[test]
fn text_in_any_script_is_encoded_as_utf_8() {
    for source in ["café", "日本語", "🎉", "Привет", "e\u{301}", "\u{0}\u{1f}"] {
        let (src, svg) = made(source, OPENING).unwrap();
        assert!(src.starts_with("data:image/png;base64,") && svg.starts_with("<svg "));
    }
}

#[test]
fn the_tool_is_the_registry_s() {
    assert_eq!(ToolKey::QrCodeGenerator.tool().name, "QR Code Generator");
    assert_eq!(Svg::LABEL, "SVG");
}
