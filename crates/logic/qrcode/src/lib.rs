//! The QR Code Generator's byte-mode encoder, with PNG and SVG output
//! (ADR-0035 §5).

mod ec;
mod encode;
mod matrix;
mod png;
mod svg;

use encode::EcLevel;
use matrix::QrMatrix;

/// Light modules around the symbol, on each side.
const MARGIN: usize = 2;

/// A finished symbol, row by row; `true` is dark.
struct Symbol {
    modules: Vec<bool>,
    size: usize,
}

fn symbol(data: &str, ec: &str) -> Result<Symbol, String> {
    if data.is_empty() {
        return Err("Data must not be empty".into());
    }

    let ec_level = EcLevel::parse(ec).ok_or("Invalid EC level. Use L, M, Q, or H")?;

    let (version, codewords) =
        encode::encode_data(data.as_bytes(), ec_level).ok_or("Data too large for QR code")?;

    let interleaved = encode::interleave(version, ec_level, &codewords);
    Ok(Symbol {
        modules: QrMatrix::build(version, ec_level, &interleaved),
        size: matrix::matrix_size(version),
    })
}

/// Derive the per-module pixel size so the rendered QR is about `size` pixels
/// on a side. `size` is the requested TOTAL image dimension in pixels.
///
/// Previously `size` was used directly as the per-module pixel size, which
/// inflated the output to `(qr_size + 2*margin) * size` pixels — e.g. a 29-
/// module code at size 512 became 14848px (~220 megapixels, ~880MB decoded),
/// spiking RAM and stalling paint while dragging the size slider.
fn module_pixel_size(size: u32, qr_size: usize, margin: usize) -> usize {
    let modules_per_side = qr_size + 2 * margin;
    (size as usize / modules_per_side).max(1)
}

/// A QR code of `data` as a PNG data URL, about `size` pixels on a side. `fg`
/// and `bg` are `#RRGGBB` colours, and `ec` is `L`, `M`, `Q` or `H`.
pub fn qr_png_data_url(
    data: &str,
    size: u32,
    fg: &str,
    bg: &str,
    ec: &str,
) -> Result<String, String> {
    let symbol = symbol(data, ec)?;
    let pixel_size = module_pixel_size(size, symbol.size, MARGIN);

    let (Some(fg_color), Some(bg_color)) = (png::parse_hex_color(fg), png::parse_hex_color(bg))
    else {
        return Err("Invalid color. Use #RRGGBB".into());
    };

    let png_bytes = png::encode_png(
        &symbol.modules,
        symbol.size,
        pixel_size,
        MARGIN,
        fg_color,
        bg_color,
    )
    .ok_or("Could not write the PNG")?;
    let b64 = png::base64_encode(&png_bytes);

    Ok(format!("data:image/png;base64,{b64}"))
}

/// Whether `color` is `#` and six hexadecimal digits, the only text an SVG's
/// `fill` attribute is given: a colour is written into markup as it is, so one
/// that holds a quote or a bracket must never reach it.
fn is_hex_color(color: &str) -> bool {
    matches!(color.as_bytes(), [b'#', digits @ ..]
        if digits.len() == 6 && digits.iter().all(u8::is_ascii_hexdigit))
}

/// A QR code of `data` as an SVG, about `size` pixels on a side. `fg` and `bg`
/// are `#RRGGBB` colours, written into the `fill` attributes as they are, so
/// any other text is refused.
pub fn qr_svg_string(
    data: &str,
    size: u32,
    fg: &str,
    bg: &str,
    ec: &str,
) -> Result<String, String> {
    let symbol = symbol(data, ec)?;
    if !is_hex_color(fg) || !is_hex_color(bg) {
        return Err("Invalid color. Use #RRGGBB".into());
    }
    let pixel_size = module_pixel_size(size, symbol.size, MARGIN);

    Ok(svg::build_svg(
        &symbol.modules,
        symbol.size,
        pixel_size,
        MARGIN,
        fg,
        bg,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_data_url_starts_correctly() {
        let result = qr_png_data_url("Hello", 4, "#000000", "#ffffff", "M").unwrap();
        assert!(
            result.starts_with("data:image/png;base64,"),
            "PNG data URL should start with the correct prefix"
        );
    }

    #[test]
    fn svg_contains_tags() {
        let result = qr_svg_string("Hello", 4, "#000000", "#ffffff", "M").unwrap();
        assert!(result.contains("<svg"), "SVG should contain <svg tag");
        assert!(result.contains("</svg>"), "SVG should contain closing tag");
    }

    #[test]
    fn empty_data_returns_error() {
        assert_eq!(
            qr_png_data_url("", 4, "#000000", "#ffffff", "M"),
            Err("Data must not be empty".to_owned())
        );
    }

    #[test]
    fn each_refusal_has_its_message_in_this_order() {
        let long = "a".repeat(3000);
        let refused = |data: &str, color: &str, level: &str| {
            let error = qr_png_data_url(data, 64, color, "#ffffff", level).unwrap_err();
            // Both outputs refuse alike.
            let svg = qr_svg_string(data, 64, color, "#ffffff", level);
            assert_eq!(svg, Err(error.clone()));
            error
        };
        assert_eq!(refused("", "#f", "X"), "Data must not be empty");
        assert_eq!(
            refused(&long, "#f", "X"),
            "Invalid EC level. Use L, M, Q, or H"
        );
        assert_eq!(refused(&long, "#f", "L"), "Data too large for QR code");
        assert_eq!(refused("a", "#f", "L"), "Invalid color. Use #RRGGBB");
    }

    #[test]
    fn a_color_the_png_cannot_read_is_an_error_in_either_place() {
        let invalid = Err("Invalid color. Use #RRGGBB".to_owned());
        for color in ["", "#fff", "red", "abc€45"] {
            assert_eq!(qr_png_data_url("Hello", 64, color, "#ffffff", "M"), invalid);
            assert_eq!(qr_png_data_url("Hello", 64, "#000000", color, "M"), invalid);
        }
    }

    #[test]
    fn the_svg_writes_colors_as_given() {
        let svg = qr_svg_string("Hello", 64, "#Ff00aA", "#0123ef", "M").unwrap();
        assert!(svg.contains("fill=\"#Ff00aA\""));
        assert!(svg.contains("fill=\"#0123ef\""));
    }

    #[test]
    fn the_svg_refuses_a_color_that_is_not_hash_and_six_hex_digits() {
        let invalid = Err("Invalid color. Use #RRGGBB".to_owned());
        let refused = [
            "",
            "#",
            "#fff",
            "#fffff",
            "#fffffff",
            "ffffff",
            "##fffff",
            "#fffffg",
            "#ffffff ",
            " #ffffff",
            "red",
            "rgb(0,0,0)",
            "#ffffff\"/><script>alert(1)</script>",
            "#ffffff\" onload=\"x",
            "#ffffé",
            "#ＡＡＡＡＡＡ",
        ];
        for color in refused {
            assert_eq!(qr_svg_string("Hello", 64, color, "#ffffff", "M"), invalid);
            assert_eq!(qr_svg_string("Hello", 64, "#000000", color, "M"), invalid);
        }
    }

    #[test]
    fn a_color_is_hash_and_six_hex_digits() {
        for color in ["#000000", "#ffffff", "#FFFFFF", "#09afAF", "#a1B2c3"] {
            assert!(is_hex_color(color), "{color}");
        }
    }

    #[test]
    fn module_pixel_size_keeps_total_within_requested_size() {
        // A 25-module code (+2 margin each side = 29) at a requested 512px must
        // stay at or under 512px total — not balloon to 29 * 512 = 14848px.
        assert_eq!(module_pixel_size(512, 25, 2), 17);
        assert_eq!(module_pixel_size(58, 25, 2), 2);
        assert_eq!(module_pixel_size(57, 25, 2), 1);
        // The margin counts on both sides: 25 + 4 + 4 = 33.
        assert_eq!(module_pixel_size(62, 25, 4), 1);
    }

    #[test]
    fn module_pixel_size_never_zero_for_tiny_size() {
        // Even when size < modules-per-side, every module must be at least 1px.
        assert_eq!(module_pixel_size(4, 25, 2), 1);
        assert_eq!(module_pixel_size(0, 25, 2), 1);
    }

    #[test]
    fn different_ec_levels_produce_different_output() {
        let result_l = qr_svg_string("Hello", 4, "#000000", "#ffffff", "L").unwrap();
        let result_h = qr_svg_string("Hello", 4, "#000000", "#ffffff", "H").unwrap();
        assert_ne!(
            result_l, result_h,
            "Different EC levels should produce different output"
        );
    }
}
