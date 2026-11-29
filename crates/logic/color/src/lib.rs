//! Parses a color in one of six formats and writes it in all of them.

pub mod convert;
pub mod format;
pub mod parse;

/// One color written in all six formats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorResult {
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub lab: String,
    pub lch: String,
    pub oklch: String,
}

/// Converts `source`, written in `source_format`, to all six formats.
/// The source format's field holds `source` exactly as given.
pub fn convert_color(source: &str, source_format: &str) -> Result<ColorResult, String> {
    let rgb = match source_format {
        "hex" => {
            let _ = validate_hex(source)?;
            parse::parse_hex(source)?
        }
        "rgb" => parse::parse_rgb(source)?,
        "hsl" => {
            let hsl = parse::parse_hsl(source)?;
            convert::hsl_to_rgb(hsl)
        }
        "lab" => {
            let lab = parse::parse_lab(source)?;
            convert::lab_to_rgb(lab)
        }
        "lch" => {
            let lch = parse::parse_lch(source)?;
            convert::lch_to_rgb(lch)
        }
        "oklch" => {
            let oklch = parse::parse_oklch(source)?;
            convert::oklch_to_rgb(oklch)
        }
        _ => return Err(format!("Unsupported color format: {}", source_format)),
    };

    let value = |format: &str, converted: String| {
        if format == source_format {
            source.to_string()
        } else {
            converted
        }
    };
    Ok(ColorResult {
        hex: value("hex", format::format_hex(rgb)),
        rgb: value("rgb", format::format_rgb(rgb)),
        hsl: value("hsl", format::format_hsl(convert::rgb_to_hsl(rgb))),
        lab: value("lab", format::format_lab(convert::rgb_to_lab(rgb))),
        lch: value("lch", format::format_lch(convert::rgb_to_lch(rgb))),
        oklch: value("oklch", format::format_oklch(convert::rgb_to_oklch(rgb))),
    })
}

/// Validate hex format (same as parse_hex but returns the cleaned string).
fn validate_hex(hex: &str) -> Result<String, String> {
    let clean = hex.trim_start_matches('#').to_ascii_lowercase();
    if (clean.len() == 3 || clean.len() == 6) && clean.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(clean)
    } else {
        Err("Invalid hex color format. Use #111 or #111111".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(source: &str, format: &str) -> ColorResult {
        convert_color(source, format).unwrap()
    }

    // --- Canonical example ---

    #[test]
    fn hex_to_all_formats() {
        let r = convert("#c08081", "hex");
        assert_eq!(r.hex, "#c08081");
        assert_eq!(r.rgb, "rgb(192, 128, 129)");
        assert_eq!(r.hsl, "hsl(359.06 33.68% 62.75%)");
        assert_eq!(r.lab, "lab(60.10 24.90 9.63)");
        assert_eq!(r.lch, "lch(60.10 26.70 21.15)");
        assert_eq!(r.oklch, "oklch(0.6655 0.0797 18.38)");
    }

    #[test]
    fn rgb_to_all_formats() {
        let r = convert("rgb(192, 128, 129)", "rgb");
        assert_eq!(r.hex, "#c08081");
        assert_eq!(r.hsl, "hsl(359.06 33.68% 62.75%)");
        assert_eq!(r.lab, "lab(60.10 24.90 9.63)");
        assert_eq!(r.lch, "lch(60.10 26.70 21.15)");
        assert_eq!(r.oklch, "oklch(0.6655 0.0797 18.38)");
    }

    #[test]
    fn hsl_to_all_formats() {
        let r = convert("hsl(359.06 33.68% 62.75%)", "hsl");
        assert_eq!(r.hex, "#c08081");
        assert_eq!(r.rgb, "rgb(192, 128, 129)");
        assert_eq!(r.lab, "lab(60.10 24.90 9.63)");
        assert_eq!(r.lch, "lch(60.10 26.70 21.15)");
        assert_eq!(r.oklch, "oklch(0.6655 0.0797 18.38)");
    }

    #[test]
    fn lab_to_all_formats() {
        let r = convert("lab(60.10 24.90 9.63)", "lab");
        assert_eq!(r.hex, "#c08081");
        assert_eq!(r.rgb, "rgb(192, 128, 129)");
        assert_eq!(r.hsl, "hsl(359.06 33.68% 62.75%)");
        assert_eq!(r.lch, "lch(60.10 26.70 21.15)");
        assert_eq!(r.oklch, "oklch(0.6655 0.0797 18.38)");
    }

    #[test]
    fn lch_to_all_formats() {
        let r = convert("lch(60.10 26.70 21.15)", "lch");
        assert_eq!(r.hex, "#c08081");
        assert_eq!(r.rgb, "rgb(192, 128, 129)");
        assert_eq!(r.hsl, "hsl(359.06 33.68% 62.75%)");
        assert_eq!(r.lab, "lab(60.10 24.90 9.63)");
        assert_eq!(r.oklch, "oklch(0.6655 0.0797 18.38)");
    }

    #[test]
    fn oklch_to_all_formats() {
        let r = convert("oklch(0.6655 0.0797 18.38)", "oklch");
        assert_eq!(r.hex, "#c08081");
        assert_eq!(r.rgb, "rgb(192, 128, 129)");
        assert_eq!(r.hsl, "hsl(359.06 33.68% 62.75%)");
        assert_eq!(r.lab, "lab(60.10 24.90 9.63)");
        assert_eq!(r.lch, "lch(60.10 26.70 21.15)");
    }

    // --- 3-digit hex ---

    #[test]
    fn hex_3digit_f00() {
        let r = convert("#f00", "hex");
        assert_eq!(r.rgb, "rgb(255, 0, 0)");
    }

    #[test]
    fn hex_3digit_abc() {
        let r = convert("#abc", "hex");
        assert_eq!(r.rgb, "rgb(170, 187, 204)");
    }

    #[test]
    fn hex_3digit_fff() {
        let r = convert("#fff", "hex");
        assert_eq!(r.rgb, "rgb(255, 255, 255)");
    }

    #[test]
    fn hex_3digit_000() {
        let r = convert("#000", "hex");
        assert_eq!(r.rgb, "rgb(0, 0, 0)");
    }

    // --- Hex without # ---

    #[test]
    fn hex_no_hash_6digit() {
        let r = convert("ff0000", "hex");
        assert_eq!(r.rgb, "rgb(255, 0, 0)");
    }

    #[test]
    fn hex_no_hash_3digit() {
        let r = convert("abc", "hex");
        assert_eq!(r.rgb, "rgb(170, 187, 204)");
    }

    // --- Pure colors ---

    #[test]
    fn pure_black() {
        let r = convert("#000000", "hex");
        assert_eq!(r.rgb, "rgb(0, 0, 0)");
        assert_eq!(r.hsl, "hsl(0.00 0.00% 0.00%)");
    }

    #[test]
    fn pure_white() {
        let r = convert("#ffffff", "hex");
        assert_eq!(r.rgb, "rgb(255, 255, 255)");
        assert_eq!(r.hsl, "hsl(0.00 0.00% 100.00%)");
    }

    #[test]
    fn pure_red() {
        let r = convert("#ff0000", "hex");
        assert_eq!(r.rgb, "rgb(255, 0, 0)");
        assert_eq!(r.hsl, "hsl(0.00 100.00% 50.00%)");
    }

    #[test]
    fn pure_green() {
        let r = convert("#00ff00", "hex");
        assert_eq!(r.rgb, "rgb(0, 255, 0)");
        assert_eq!(r.hsl, "hsl(120.00 100.00% 50.00%)");
    }

    #[test]
    fn pure_blue() {
        let r = convert("#0000ff", "hex");
        assert_eq!(r.rgb, "rgb(0, 0, 255)");
        assert_eq!(r.hsl, "hsl(240.00 100.00% 50.00%)");
    }

    // --- Boundary values ---

    #[test]
    fn rgb_min() {
        let r = convert("rgb(0, 0, 0)", "rgb");
        assert_eq!(r.hex, "#000000");
    }

    #[test]
    fn rgb_max() {
        let r = convert("rgb(255, 255, 255)", "rgb");
        assert_eq!(r.hex, "#ffffff");
    }

    #[test]
    fn hsl_min() {
        let r = convert("hsl(0 0% 0%)", "hsl");
        assert_eq!(r.hex, "#000000");
    }

    #[test]
    fn hsl_white() {
        let r = convert("hsl(0 0% 100%)", "hsl");
        assert_eq!(r.hex, "#ffffff");
    }

    #[test]
    fn hsl_red() {
        let r = convert("hsl(0 100% 50%)", "hsl");
        assert_eq!(r.hex, "#ff0000");
    }

    #[test]
    fn oklch_min() {
        let r = convert("oklch(0 0 0)", "oklch");
        assert_eq!(r.hex, "#000000");
    }

    #[test]
    fn oklch_white() {
        let r = convert("oklch(1 0 0)", "oklch");
        assert_eq!(r.hex, "#ffffff");
    }

    // --- Whole outputs ---

    // Expected values come from a wasm build of `develop`'s crate. Greys are
    // below: their hue and the sign of their zero a and b are rounding residue.
    #[test]
    fn every_field_in_every_format() {
        let cases: &[(&str, &str, [&str; 6])] = &[
            ("hex", "#010203", ["#010203", "rgb(1, 2, 3)", "hsl(210.00 50.00% 0.78%)", "lab(0.51 -0.12 -0.47)", "lch(0.51 0.49 255.42)", "oklch(0.0823 0.0080 240.75)"]),
            ("hex", "#0a0b0c", ["#0a0b0c", "rgb(10, 11, 12)", "hsl(210.00 9.09% 4.31%)", "lab(2.98 -0.12 -0.51)", "lch(2.98 0.52 256.98)", "oklch(0.1489 0.0027 248.08)"]),
            ("hex", "#3b82f6", ["#3b82f6", "rgb(59, 130, 246)", "hsl(217.22 91.22% 59.80%)", "lab(55.63 17.54 -64.42)", "lch(55.63 66.77 285.23)", "oklch(0.6231 0.1880 259.81)"]),
            ("hex", "#123456", ["#123456", "rgb(18, 52, 86)", "hsl(210.00 65.38% 20.39%)", "lab(21.04 1.05 -24.10)", "lch(21.04 24.12 272.50)", "oklch(0.3192 0.0725 251.17)"]),
            ("hex", "#fe0100", ["#fe0100", "rgb(254, 1, 0)", "hsl(0.24 100.00% 49.80%)", "lab(53.06 79.79 67.01)", "lch(53.06 104.19 40.03)", "oklch(0.6263 0.2567 29.26)"]),
            ("hex", "#ff8000", ["#ff8000", "rgb(255, 128, 0)", "hsl(30.12 100.00% 50.00%)", "lab(67.05 42.83 74.02)", "lch(67.05 85.51 59.95)", "oklch(0.7319 0.1858 52.98)"]),
            ("hex", "#80ff00", ["#80ff00", "rgb(128, 255, 0)", "hsl(89.88 100.00% 50.00%)", "lab(89.91 -67.79 85.82)", "lch(89.91 109.36 128.30)", "oklch(0.8907 0.2644 135.89)"]),
            ("hex", "#00ff80", ["#00ff80", "rgb(0, 255, 128)", "hsl(150.12 100.00% 50.00%)", "lab(88.48 -76.75 46.57)", "lch(88.48 89.78 148.75)", "oklch(0.8751 0.2344 151.18)"]),
            ("hex", "#0080ff", ["#0080ff", "rgb(0, 128, 255)", "hsl(209.88 100.00% 50.00%)", "lab(54.71 18.78 -70.92)", "lch(54.71 73.36 284.83)", "oklch(0.6152 0.2108 256.10)"]),
            ("hex", "#8000ff", ["#8000ff", "rgb(128, 0, 255)", "hsl(270.12 100.00% 50.00%)", "lab(40.91 83.17 -93.29)", "lch(40.91 124.98 311.72)", "oklch(0.5305 0.2931 293.94)"]),
            ("hex", "#ff0080", ["#ff0080", "rgb(255, 0, 128)", "hsl(329.88 100.00% 50.00%)", "lab(54.89 84.53 4.08)", "lch(54.89 84.63 2.76)", "oklch(0.6453 0.2603 2.47)"]),
            ("hex", "#ffff00", ["#ffff00", "rgb(255, 255, 0)", "hsl(60.00 100.00% 50.00%)", "lab(97.14 -21.55 94.48)", "lch(97.14 96.91 102.85)", "oklch(0.9680 0.2110 109.77)"]),
            ("hex", "#00ffff", ["#00ffff", "rgb(0, 255, 255)", "hsl(180.00 100.00% 50.00%)", "lab(91.11 -48.09 -14.13)", "lch(91.11 50.12 196.38)", "oklch(0.9054 0.1546 194.77)"]),
            ("hex", "#ff00ff", ["#ff00ff", "rgb(255, 0, 255)", "hsl(300.00 100.00% 50.00%)", "lab(60.32 98.23 -60.82)", "lch(60.32 115.54 328.23)", "oklch(0.7017 0.3225 328.36)"]),
            ("hex", "#40bfbf", ["#40bfbf", "rgb(64, 191, 191)", "hsl(180.00 49.80% 50.00%)", "lab(70.95 -33.79 -10.16)", "lch(70.95 35.28 196.74)", "oklch(0.7369 0.1087 195.05)"]),
            ("hex", "#bf4040", ["#bf4040", "rgb(191, 64, 64)", "hsl(0.00 49.80% 50.00%)", "lab(45.79 50.76 28.41)", "lch(45.79 58.17 29.24)", "oklch(0.5523 0.1631 24.18)"]),
            ("hex", "##ABC", ["##ABC", "rgb(170, 187, 204)", "hsl(210.00 25.00% 73.33%)", "lab(75.10 -2.29 -10.53)", "lch(75.10 10.77 257.72)", "oklch(0.7844 0.0307 248.22)"]),
            ("rgb", "rgb( 10 , 200 , +30 )", ["#0ac81e", "rgb( 10 , 200 , +30 )", "hsl(126.32 90.48% 41.18%)", "lab(70.50 -70.51 64.94)", "lch(70.50 95.86 137.36)", "oklch(0.7228 0.2385 143.16)"]),
            ("rgb", "rgb(255,254,0)", ["#fffe00", "rgb(255,254,0)", "hsl(59.76 100.00% 50.00%)", "lab(96.88 -21.08 94.29)", "lch(96.88 96.62 102.60)", "oklch(0.9659 0.2102 109.47)"]),
            ("hsl", "hsl(30 80% 40%)", ["#b86614", "rgb(184, 102, 20)", "hsl(30 80% 40%)", "lab(51.55 27.68 54.90)", "lch(51.55 61.49 63.24)", "oklch(0.5925 0.1351 57.93)"]),
            ("hsl", "hsl(90 70 60)", ["#99e052", "rgb(153, 224, 82)", "hsl(90 70 60)", "lab(82.21 -44.57 60.55)", "lch(82.21 75.19 126.36)", "oklch(0.8315 0.1872 131.93)"]),
            ("hsl", "hsl(150 60% 30%%)", ["#1f7a4d", "rgb(31, 122, 77)", "hsl(150 60% 30%%)", "lab(45.28 -37.41 17.27)", "lch(45.28 41.21 155.22)", "oklch(0.5154 0.1102 156.80)"]),
            ("hsl", "hsl(210 50% 70%)", ["#8cb3d9", "rgb(140, 179, 217)", "hsl(210 50% 70%)", "lab(71.43 -3.89 -23.35)", "lch(71.43 23.67 260.55)", "oklch(0.7520 0.0694 248.11)"]),
            ("hsl", "hsl(270 40% 55%)", ["#8c5eba", "rgb(140, 94, 186)", "hsl(270 40% 55%)", "lab(48.42 36.95 -41.68)", "lch(48.42 55.70 311.56)", "oklch(0.5706 0.1433 305.41)"]),
            ("hsl", "hsl(330 90% 45%)", ["#da0b73", "rgb(218, 11, 115)", "hsl(330 90% 45%)", "lab(47.48 74.69 0.32)", "lch(47.48 74.69 0.24)", "oklch(0.5776 0.2302 0.40)"]),
            ("hsl", "hsl(60 100% 25%)", ["#808000", "rgb(128, 128, 0)", "hsl(60 100% 25%)", "lab(51.87 -12.93 56.67)", "lch(51.87 58.13 102.85)", "oklch(0.5807 0.1266 109.77)"]),
            ("hsl", "hsl(120 30% 80%)", ["#bddbbd", "rgb(189, 219, 189)", "hsl(120 30% 80%)", "lab(84.56 -15.55 11.46)", "lch(84.56 19.31 143.61)", "oklch(0.8613 0.0519 145.11)"]),
            ("hsl", "hsl(300 75% 35%)", ["#9c169c", "rgb(156, 22, 156)", "hsl(300 75% 35%)", "lab(37.92 64.97 -40.46)", "lch(37.92 76.54 328.08)", "oklch(0.4935 0.2135 328.23)"]),
            ("hsl", "hsl(NaN 50% 50%)", ["#bf4000", "rgb(191, 64, 0)", "hsl(NaN 50% 50%)", "lab(45.29 48.86 56.49)", "lch(45.29 74.69 49.14)", "oklch(0.5468 0.1729 39.64)"]),
            ("hsl", "hsl(0 nan% 50%)", ["#000000", "rgb(0, 0, 0)", "hsl(0 nan% 50%)", "lab(0.00 0.00 0.00)", "lch(0.00 0.00 0.00)", "oklch(0.0000 0.0000 0.00)"]),
            ("hsl", "hsl(0 50% nan%)", ["#000000", "rgb(0, 0, 0)", "hsl(0 50% nan%)", "lab(0.00 0.00 0.00)", "lch(0.00 0.00 0.00)", "oklch(0.0000 0.0000 0.00)"]),
            ("lab", "lab(50 80 -80)", ["#ad30ff", "rgb(173, 48, 255)", "hsl(276.23 100.00% 59.41%)", "lab(50 80 -80)", "lch(49.76 111.70 315.33)", "oklch(0.6034 0.2788 306.66)"]),
            ("lab", "lab(5 2 -3)", ["#121016", "rgb(18, 16, 22)", "hsl(260.00 15.79% 7.45%)", "lab(5 2 -3)", "lch(5.03 3.87 301.99)", "oklch(0.1783 0.0126 300.35)"]),
            ("lab", "lab(8 -1 1)", ["#171816", "rgb(23, 24, 22)", "hsl(90.00 4.35% 9.02%)", "lab(8 -1 1)", "lch(8.07 1.57 129.38)", "oklch(0.2071 0.0042 128.69)"]),
            ("lab", "lab(70 -40 30)", ["#6dbd73", "rgb(109, 189, 115)", "hsl(124.50 37.74% 58.43%)", "lab(70 -40 30)", "lch(70.09 49.96 143.20)", "oklch(0.7283 0.1318 145.71)"]),
            ("lab", "lab(30 200 -200)", ["#0000ff", "rgb(0, 0, 255)", "hsl(240.00 100.00% 50.00%)", "lab(30 200 -200)", "lch(32.30 133.81 306.28)", "oklch(0.4520 0.3132 264.05)"]),
            ("lab", "lab(100 -200 200)", ["#00ff00", "rgb(0, 255, 0)", "hsl(120.00 100.00% 50.00%)", "lab(100 -200 200)", "lch(87.73 119.78 136.02)", "oklch(0.8664 0.2948 142.50)"]),
            ("lab", "lab(45 20 -35)", ["#6b62a5", "rgb(107, 98, 165)", "hsl(248.06 27.13% 51.57%)", "lab(45 20 -35)", "lch(45.05 40.14 299.53)", "oklch(0.5340 0.1034 288.55)"]),
            ("lch", "lch(50 60 120)", ["#5c830b", "rgb(92, 131, 11)", "hsl(79.50 84.51% 27.84%)", "lab(50.13 -30.18 52.11)", "lch(50 60 120)", "oklch(0.5600 0.1424 127.86)"]),
            ("lch", "lch(5 3 300)", ["#111015", "rgb(17, 16, 21)", "hsl(252.00 13.51% 7.25%)", "lab(4.91 1.43 -2.76)", "lch(5 3 300)", "oklch(0.1766 0.0103 294.49)"]),
            ("lch", "lch(75 500 45)", ["#ff0000", "rgb(255, 0, 0)", "hsl(0.00 100.00% 50.00%)", "lab(53.24 80.09 67.20)", "lch(75 500 45)", "oklch(0.6280 0.2577 29.23)"]),
            ("lch", "lch(62 40 210)", ["#00a8b8", "rgb(0, 168, 184)", "hsl(185.22 100.00% 36.08%)", "lab(62.90 -30.08 -18.50)", "lch(62 40 210)", "oklch(0.6685 0.1146 206.77)"]),
            ("lch", "lch(40 30 0)", ["#8b4a5f", "rgb(139, 74, 95)", "hsl(340.62 30.52% 41.76%)", "lab(39.94 30.06 0.05)", "lch(40 30 0)", "oklch(0.4940 0.0911 0.34)"]),
            ("oklch", "oklch(0.5 0.2 30)", ["#ba0d01", "rgb(186, 13, 1)", "hsl(3.89 98.93% 36.67%)", "lab(39.13 61.76 52.80)", "lch(39.13 81.25 40.53)", "oklch(0.5 0.2 30)"]),
            ("oklch", "oklch(0.1 0.01 200)", ["#010404", "rgb(1, 4, 4)", "hsl(180.00 60.00% 0.98%)", "lab(0.92 -0.78 -0.28)", "lch(0.92 0.83 199.41)", "oklch(0.1 0.01 200)"]),
            ("oklch", "oklch(0.7 0.4 150)", ["#00d600", "rgb(0, 214, 0)", "hsl(120.00 100.00% 41.96%)", "lab(74.88 -75.50 72.87)", "lch(74.88 104.94 136.02)", "oklch(0.7 0.4 150)"]),
            ("oklch", "oklch(0.12 0.005 90)", ["#060604", "rgb(6, 6, 4)", "hsl(60.00 20.00% 1.96%)", "lab(1.61 -0.28 0.76)", "lch(1.61 0.81 110.17)", "oklch(0.12 0.005 90)"]),
            ("oklch", "oklch(0.62 0.19 260)", ["#3a81f6", "rgb(58, 129, 246)", "hsl(217.34 91.26% 59.61%)", "lab(55.33 18.05 -64.91)", "lch(55.33 67.37 285.54)", "oklch(0.62 0.19 260)"]),
            ("oklch", "oklch(0.8 0.1 320)", ["#dba9e6", "rgb(219, 169, 230)", "hsl(289.18 54.95% 78.24%)", "lab(75.54 28.73 -23.60)", "lch(75.54 37.19 320.60)", "oklch(0.8 0.1 320)"]),
        ];
        for &(format, input, expected) in cases {
            let r = convert(input, format);
            assert_eq!(
                [r.hex, r.rgb, r.hsl, r.lab, r.lch, r.oklch],
                expected,
                "{format} {input}"
            );
        }
    }

    // NaN passes every range check. In LAB, LCH and OKLCH it ends as white,
    // because `clamp` turns it into 1. In HSL it ends as the channel 0.
    #[test]
    fn greys_and_nan() {
        let cases = [
            ("hex", "#808080", "#808080"),
            ("rgb", "rgb(-0,0,0)", "#000000"),
            ("hsl", "hsl(180 100% 100%)", "#ffffff"),
            ("hsl", "hsl(240 0% 50%)", "#808080"),
            ("lab", "lab(nan 0 0)", "#ffffff"),
            ("lch", "lch(0 0 nan)", "#ffffff"),
            ("oklch", "oklch(nan 0 0)", "#ffffff"),
            ("oklch", "oklch(1 inf 10)", "#ffffff"),
        ];
        for (format, input, hex) in cases {
            assert_eq!(convert(input, format).hex, hex, "{format} {input}");
        }
    }

    #[test]
    fn the_source_format_keeps_the_input_as_written() {
        let r = convert("##ABC", "hex");
        assert_eq!(r.hex, "##ABC");
        assert_eq!(r.rgb, "rgb(170, 187, 204)");
    }

    #[test]
    fn range_ends_are_accepted() {
        let cases = [
            ("lab", "lab(0 -200 -200)", "#005fff"),
            ("lab", "lab(100 200 200)", "#ff0000"),
            ("lch", "lch(100 0 359.99)", "#ffffff"),
            ("lch", "lch(0 inf 0)", "#ffffff"),
            ("oklch", "oklch(1 0 359.99)", "#ffffff"),
            ("oklch", "oklch(0 0 0)", "#000000"),
            ("hsl", "hsl(359.999 100% 100%)", "#ffffff"),
            ("hsl", "hsl(0 100 100)", "#ffffff"),
        ];
        for (format, input, hex) in cases {
            assert_eq!(convert(input, format).hex, hex, "{format} {input}");
        }
    }

    // --- Error handling ---

    #[test]
    fn errors_say_what_is_wrong() {
        let cases = [
            ("hex", "#invalid", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "invalid", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#12345", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#ff000080", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "   ", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#12", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#1234", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#ggg", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#12345g", "Invalid hex color format. Use #111 or #111111"),
            ("hex", "#é1", "Invalid hex color format. Use #111 or #111111"),
            ("hex", " #fff", "Invalid hex color format. Use #111 or #111111"),
            ("rgb", "rgb(invalid)", "Invalid RGB color format"),
            ("rgb", "", "Invalid RGB color format"),
            ("rgb", "   ", "Invalid RGB color format"),
            ("rgb", "rgb(1,2)", "Invalid RGB color format"),
            ("rgb", "rgb(1,2,3,4)", "Invalid RGB color format"),
            ("rgb", "rgb(1,2,3", "Invalid RGB color format"),
            ("rgb", "RGB(1,2,3)", "Invalid RGB color format"),
            ("rgb", "rgb(a,2,3)", "Invalid RGB color format: contains non-numeric values"),
            ("rgb", "rgb(1,b,3)", "Invalid RGB color format: contains non-numeric values"),
            ("rgb", "rgb(1,2,c)", "Invalid RGB color format: contains non-numeric values"),
            ("rgb", "rgb(1.5,2,3)", "Invalid RGB color format: contains non-numeric values"),
            ("rgb", "rgb(2147483648,0,0)", "Invalid RGB color format: contains non-numeric values"),
            ("rgb", "rgb(256,0,0)", "Invalid RGB red value: 256. Must be between 0 and 255"),
            ("rgb", "rgb(0,256,0)", "Invalid RGB green value: 256. Must be between 0 and 255"),
            ("rgb", "rgb(0,0,256)", "Invalid RGB blue value: 256. Must be between 0 and 255"),
            ("rgb", "rgb(-1,0,0)", "Invalid RGB red value: -1. Must be between 0 and 255"),
            ("rgb", "rgb(0,-1,0)", "Invalid RGB green value: -1. Must be between 0 and 255"),
            ("rgb", "rgb(0,0,-1)", "Invalid RGB blue value: -1. Must be between 0 and 255"),
            ("rgb", "rgb(300,300,300)", "Invalid RGB red value: 300. Must be between 0 and 255"),
            ("rgb", "rgb(256,x,0)", "Invalid RGB color format: contains non-numeric values"),
            ("hsl", "hsl(invalid)", "Invalid HSL color format"),
            ("hsl", "", "Invalid HSL color format"),
            ("hsl", "hsl(0, 101%, 50%)", "Invalid HSL color format: contains non-numeric values"),
            ("hsl", "hsl(0, 0%, 101%)", "Invalid HSL color format: contains non-numeric values"),
            ("hsl", "hsl(0 101% 50%)", "Invalid HSL saturation value: 101%. Must be between 0% and 100%"),
            ("hsl", "hsl(360 101% 50%)", "Invalid HSL hue value: 360. Must be between 0 and 359"),
            ("hsl", "hsl(0 0% 101%)", "Invalid HSL lightness value: 101%. Must be between 0% and 100%"),
            ("hsl", "hsl(360 0% 0%)", "Invalid HSL hue value: 360. Must be between 0 and 359"),
            ("hsl", "hsl(-1 0% 0%)", "Invalid HSL hue value: -1. Must be between 0 and 359"),
            ("hsl", "hsl(360.5 0% 0%)", "Invalid HSL hue value: 360.5. Must be between 0 and 359"),
            ("hsl", "hsl(-0.5 0 0)", "Invalid HSL hue value: -0.5. Must be between 0 and 359"),
            ("hsl", "hsl(inf 0 0)", "Invalid HSL hue value: 9223372036854775807. Must be between 0 and 359"),
            ("hsl", "hsl(-inf 0 0)", "Invalid HSL hue value: -9223372036854775808. Must be between 0 and 359"),
            ("hsl", "hsl(1e300 0 0)", "Invalid HSL hue value: 9223372036854775807. Must be between 0 and 359"),
            ("hsl", "hsl(0 100.5% 0%)", "Invalid HSL saturation value: 100.5%. Must be between 0% and 100%"),
            ("hsl", "hsl(0 -1% 0%)", "Invalid HSL saturation value: -1%. Must be between 0% and 100%"),
            ("hsl", "hsl(0 0% 100.5%)", "Invalid HSL lightness value: 100.5%. Must be between 0% and 100%"),
            ("hsl", "hsl(0 0% -1%)", "Invalid HSL lightness value: -1%. Must be between 0% and 100%"),
            ("hsl", "hsl(x 0 0)", "Invalid HSL color format: contains non-numeric values"),
            ("hsl", "hsl(0 x 0)", "Invalid HSL color format: contains non-numeric values"),
            ("hsl", "hsl(0 0 x)", "Invalid HSL color format: contains non-numeric values"),
            ("hsl", "hsl(0% 0 0)", "Invalid HSL color format: contains non-numeric values"),
            ("hsl", "hsl(0 0)", "Invalid HSL color format"),
            ("hsl", "hsl(0 0 0 0)", "Invalid HSL color format"),
            ("hsl", "hsl(0 0 0", "Invalid HSL color format"),
            ("lab", "lab(invalid)", "Invalid LAB color format"),
            ("lab", "", "Invalid LAB color format"),
            ("lab", "lab(x 0 0)", "Invalid LAB color format: contains non-numeric values"),
            ("lab", "lab(0 x 0)", "Invalid LAB color format: contains non-numeric values"),
            ("lab", "lab(0 0 x)", "Invalid LAB color format: contains non-numeric values"),
            ("lab", "lab(0 0)", "Invalid LAB color format"),
            ("lab", "lab(0 0 0 0)", "Invalid LAB color format"),
            ("lab", "lab(0 0 0", "Invalid LAB color format"),
            ("lab", "lab(50% 0 0)", "Invalid LAB color format: contains non-numeric values"),
            ("lch", "lch(invalid)", "Invalid LCH color format"),
            ("lch", "", "Invalid LCH color format"),
            ("lch", "lch(x 0 0)", "Invalid LCH color format: contains non-numeric values"),
            ("lch", "lch(0 x 0)", "Invalid LCH color format: contains non-numeric values"),
            ("lch", "lch(0 0 x)", "Invalid LCH color format: contains non-numeric values"),
            ("lch", "lch(0 0)", "Invalid LCH color format"),
            ("lch", "lch(0 0 0 0)", "Invalid LCH color format"),
            ("lch", "lch(0 0 0", "Invalid LCH color format"),
            ("lch", "lch(50% 0 0)", "Invalid LCH color format: contains non-numeric values"),
            ("oklch", "oklch(invalid)", "Invalid OKLCH color format"),
            ("oklch", "", "Invalid OKLCH color format"),
            ("oklch", "oklch(x 0 0)", "Invalid OKLCH color format: contains non-numeric values"),
            ("oklch", "oklch(0 x 0)", "Invalid OKLCH color format: contains non-numeric values"),
            ("oklch", "oklch(0 0 x)", "Invalid OKLCH color format: contains non-numeric values"),
            ("oklch", "oklch(0 0)", "Invalid OKLCH color format"),
            ("oklch", "oklch(0 0 0 0)", "Invalid OKLCH color format"),
            ("oklch", "oklch(0 0 0", "Invalid OKLCH color format"),
            ("oklch", "oklch(50% 0 0)", "Invalid OKLCH color format: contains non-numeric values"),
            ("lab", "lab(-0.5 0 0)", "Invalid LAB lightness value: -0.5. Must be between 0 and 100"),
            ("lab", "lab(100.5 0 0)", "Invalid LAB lightness value: 100.5. Must be between 0 and 100"),
            ("lab", "lab(101 0 0)", "Invalid LAB lightness value: 101. Must be between 0 and 100"),
            ("lab", "lab(0 -200.5 0)", "Invalid LAB a value: -200.5. Must be between -200 and 200"),
            ("lab", "lab(0 200.5 0)", "Invalid LAB a value: 200.5. Must be between -200 and 200"),
            ("lab", "lab(0 -201 0)", "Invalid LAB a value: -201. Must be between -200 and 200"),
            ("lab", "lab(0 201 0)", "Invalid LAB a value: 201. Must be between -200 and 200"),
            ("lab", "lab(0 0 -201)", "Invalid LAB b value: -201. Must be between -200 and 200"),
            ("lab", "lab(0 0 201)", "Invalid LAB b value: 201. Must be between -200 and 200"),
            ("lab", "lab(inf 0 0)", "Invalid LAB lightness value: 9223372036854775807. Must be between 0 and 100"),
            ("lch", "lch(-1 0 0)", "Invalid LCH lightness value: -1. Must be between 0 and 100"),
            ("lch", "lch(100.5 0 0)", "Invalid LCH lightness value: 100.5. Must be between 0 and 100"),
            ("lch", "lch(0 -0.5 0)", "Invalid LCH chroma value: -0.5. Must be 0 or greater"),
            ("lch", "lch(0 0 -1)", "Invalid LCH hue value: -1. Must be between 0 and 359"),
            ("lch", "lch(0 0 360)", "Invalid LCH hue value: 360. Must be between 0 and 359"),
            ("lch", "lch(0 0 360.25)", "Invalid LCH hue value: 360.25. Must be between 0 and 359"),
            ("oklch", "oklch(-0.5 0 0)", "Invalid OKLCH lightness value: -0.5. Must be between 0 and 1"),
            ("oklch", "oklch(1.5 0 0)", "Invalid OKLCH lightness value: 1.5. Must be between 0 and 1"),
            ("oklch", "oklch(2 0 0)", "Invalid OKLCH lightness value: 2. Must be between 0 and 1"),
            ("oklch", "oklch(0 -0.5 0)", "Invalid OKLCH chroma value: -0.5. Must be 0 or greater"),
            ("oklch", "oklch(0 0 -1)", "Invalid OKLCH hue value: -1. Must be between 0 and 359"),
            ("oklch", "oklch(0 0 360)", "Invalid OKLCH hue value: 360. Must be between 0 and 359"),
            ("oklch", "oklch(0 -inf 0)", "Invalid OKLCH chroma value: -9223372036854775808. Must be 0 or greater"),
            ("unsupported", "#ff0000", "Unsupported color format: unsupported"),
            ("HEX", "#ff0000", "Unsupported color format: HEX"),
            ("", "", "Unsupported color format: "),
        ];
        for (format, input, message) in cases {
            assert_eq!(
                convert_color(input, format),
                Err(message.to_string()),
                "{format} {input}"
            );
        }
    }

    // --- LAB/LCH boundary ---

    #[test]
    fn lab_black() {
        let r = convert("lab(0 0 0)", "lab");
        assert_eq!(r.hex, "#000000");
    }

    #[test]
    fn lab_white() {
        let r = convert("lab(100 0 0)", "lab");
        assert_eq!(r.hex, "#ffffff");
    }

    #[test]
    fn lch_black() {
        let r = convert("lch(0 0 0)", "lch");
        assert_eq!(r.hex, "#000000");
    }

    #[test]
    fn lch_white() {
        let r = convert("lch(100 0 0)", "lch");
        assert_eq!(r.hex, "#ffffff");
    }

    // --- Round-trip consistency ---

    #[test]
    fn roundtrip_hex_rgb_hsl() {
        let hex = "#3b82f6";
        let from_hex = convert(hex, "hex");
        let from_rgb = convert(&from_hex.rgb, "rgb");
        let from_hsl = convert(&from_rgb.hsl, "hsl");

        assert_eq!(from_hex.hex, from_rgb.hex);
        assert_eq!(from_rgb.hex, from_hsl.hex);
    }

    #[test]
    fn roundtrip_hex_lab_lch() {
        let hex = "#3b82f6";
        let from_hex = convert(hex, "hex");
        let from_lab = convert(&from_hex.lab, "lab");
        let from_lch = convert(&from_lab.lch, "lch");

        assert_eq!(from_hex.hex, from_lab.hex);
        assert_eq!(from_lab.hex, from_lch.hex);
    }

    #[test]
    fn roundtrip_hex_oklch() {
        let hex = "#3b82f6";
        let from_hex = convert(hex, "hex");
        let from_oklch = convert(&from_hex.oklch, "oklch");

        assert_eq!(from_hex.hex, from_oklch.hex);
    }

    #[test]
    fn roundtrip_rgb_oklch() {
        let rgb = "rgb(59, 130, 246)";
        let from_rgb = convert(rgb, "rgb");
        let from_oklch = convert(&from_rgb.oklch, "oklch");

        assert_eq!(from_rgb.hex, from_oklch.hex);
        assert_eq!(from_rgb.rgb, from_oklch.rgb);
    }

    #[test]
    fn roundtrip_hsl_lab() {
        let hsl = "hsl(217 91% 60%)";
        let from_hsl = convert(hsl, "hsl");
        let from_lab = convert(&from_hsl.lab, "lab");

        assert_eq!(from_hsl.hex, from_lab.hex);
        assert_eq!(from_hsl.rgb, from_lab.rgb);
    }

    #[test]
    fn roundtrip_oklch_lch() {
        let oklch = "oklch(0.6655 0.0797 18.38)";
        let from_oklch = convert(oklch, "oklch");
        let from_lch = convert(&from_oklch.lch, "lch");

        assert_eq!(from_oklch.hex, from_lch.hex);
        assert_eq!(from_oklch.oklch, from_lch.oklch);
    }

    #[test]
    fn roundtrip_lab_rgb() {
        let lab = "lab(54 -4 49)";
        let from_lab = convert(lab, "lab");
        let from_rgb = convert(&from_lab.rgb, "rgb");

        assert_eq!(from_lab.hex, from_rgb.hex);
        assert_eq!(from_lab.rgb, from_rgb.rgb);
    }

    #[test]
    fn multi_conversion_consistency() {
        let hex = "#c08081";
        let first = convert(hex, "hex");
        let second = convert(&first.rgb, "rgb");
        let third = convert(&second.hsl, "hsl");

        assert_eq!(first.hex, second.hex);
        assert_eq!(second.hex, third.hex);
        assert_eq!(first.rgb, second.rgb);
        assert_eq!(second.rgb, third.rgb);
    }
}
