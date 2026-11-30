//! Color structs for internal representation, and the parsers that read them.

#[derive(Debug, Clone, Copy)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct Hsl {
    pub h: f64,
    pub s: f64,
    pub l: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Lab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Lch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

/// Parse a hex color string (with or without #, 3 or 6 digits).
pub fn parse_hex(input: &str) -> Result<Rgb, String> {
    let digits: Option<Vec<u8>> = input
        .trim_start_matches('#')
        .chars()
        .map(|c| c.to_digit(16).and_then(|digit| u8::try_from(digit).ok()))
        .collect();

    match digits.as_deref() {
        Some(&[r, g, b]) => Ok(Rgb {
            r: r * 17,
            g: g * 17,
            b: b * 17,
        }),
        Some(&[r1, r0, g1, g0, b1, b0]) => Ok(Rgb {
            r: r1 * 16 + r0,
            g: g1 * 16 + g0,
            b: b1 * 16 + b0,
        }),
        _ => Err("Invalid hex color format. Use #111 or #111111".to_string()),
    }
}

/// Parse `rgb(R, G, B)` format.
pub fn parse_rgb(input: &str) -> Result<Rgb, String> {
    // Match rgb(R, G, B) with comma separation
    let inner = input
        .strip_prefix("rgb(")
        .and_then(|s| s.strip_suffix(')'))
        .ok_or("Invalid RGB color format")?;

    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    let [r, g, b] = parts[..] else {
        return Err("Invalid RGB color format".to_string());
    };

    // All three are read before any range is checked.
    let number = |part: &str| {
        part.parse::<i32>()
            .map_err(|_| "Invalid RGB color format: contains non-numeric values".to_string())
    };
    let (r, g, b) = (number(r)?, number(g)?, number(b)?);

    let channel = |value: i32, name: &str| {
        u8::try_from(value)
            .map_err(|_| format!("Invalid RGB {name} value: {value}. Must be between 0 and 255"))
    };
    Ok(Rgb {
        r: channel(r, "red")?,
        g: channel(g, "green")?,
        b: channel(b, "blue")?,
    })
}

/// The three space-separated parts between `prefix` and `)`. `name` is the
/// format as errors write it.
fn components<'a>(input: &'a str, prefix: &str, name: &str) -> Result<[&'a str; 3], String> {
    let invalid = || format!("Invalid {name} color format");
    let inner = input
        .strip_prefix(prefix)
        .and_then(|s| s.strip_suffix(')'))
        .ok_or_else(invalid)?;

    let parts: Vec<&str> = inner.split_whitespace().collect();
    parts.try_into().map_err(|_| invalid())
}

fn numbers(parts: [&str; 3], name: &str) -> Result<[f64; 3], String> {
    let number = |part: &str| {
        part.parse::<f64>()
            .map_err(|_| format!("Invalid {name} color format: contains non-numeric values"))
    };
    let [first, second, third] = parts;
    Ok([number(first)?, number(second)?, number(third)?])
}

/// False for NaN, so NaN passes the range checks.
fn outside(value: f64, min: f64, max: f64) -> bool {
    value < min || value > max
}

/// As [`outside`], with 360 itself outside.
fn outside_hue(hue: f64) -> bool {
    hue < 0.0 || hue >= 360.0
}

/// Parse `hsl(H S% L%)` format (space-separated).
pub fn parse_hsl(input: &str) -> Result<Hsl, String> {
    let [h, s, l] = components(input, "hsl(", "HSL")?;
    let [h, s, l] = numbers([h, s.trim_end_matches('%'), l.trim_end_matches('%')], "HSL")?;

    if outside_hue(h) {
        return Err(format!(
            "Invalid HSL hue value: {}. Must be between 0 and 359",
            format_hsl_val(h)
        ));
    }
    if outside(s, 0.0, 100.0) {
        return Err(format!(
            "Invalid HSL saturation value: {}%. Must be between 0% and 100%",
            format_hsl_val(s)
        ));
    }
    if outside(l, 0.0, 100.0) {
        return Err(format!(
            "Invalid HSL lightness value: {}%. Must be between 0% and 100%",
            format_hsl_val(l)
        ));
    }

    Ok(Hsl { h, s, l })
}

/// Format a float to match JS Number behavior (strip trailing zeros but keep integer form).
#[expect(
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    reason = "the exact test picks whole numbers, and the saturating cast is how infinity has always printed"
)]
fn format_hsl_val(v: f64) -> String {
    if v == v.floor() {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// Parse `lab(L A B)` format (space-separated).
pub fn parse_lab(input: &str) -> Result<Lab, String> {
    let [l, a, b] = numbers(components(input, "lab(", "LAB")?, "LAB")?;

    if outside(l, 0.0, 100.0) {
        return Err(format!(
            "Invalid LAB lightness value: {}. Must be between 0 and 100",
            format_hsl_val(l)
        ));
    }
    if outside(a, -200.0, 200.0) {
        return Err(format!(
            "Invalid LAB a value: {}. Must be between -200 and 200",
            format_hsl_val(a)
        ));
    }
    if outside(b, -200.0, 200.0) {
        return Err(format!(
            "Invalid LAB b value: {}. Must be between -200 and 200",
            format_hsl_val(b)
        ));
    }

    Ok(Lab { l, a, b })
}

/// Parse `lch(L C H)` format (space-separated).
pub fn parse_lch(input: &str) -> Result<Lch, String> {
    let [l, c, h] = numbers(components(input, "lch(", "LCH")?, "LCH")?;

    if outside(l, 0.0, 100.0) {
        return Err(format!(
            "Invalid LCH lightness value: {}. Must be between 0 and 100",
            format_hsl_val(l)
        ));
    }
    if c < 0.0 {
        return Err(format!(
            "Invalid LCH chroma value: {}. Must be 0 or greater",
            format_hsl_val(c)
        ));
    }
    if outside_hue(h) {
        return Err(format!(
            "Invalid LCH hue value: {}. Must be between 0 and 359",
            format_hsl_val(h)
        ));
    }

    Ok(Lch { l, c, h })
}

/// Parse `oklch(L C H)` format (space-separated).
pub fn parse_oklch(input: &str) -> Result<Oklch, String> {
    let [l, c, h] = numbers(components(input, "oklch(", "OKLCH")?, "OKLCH")?;

    if outside(l, 0.0, 1.0) {
        return Err(format!(
            "Invalid OKLCH lightness value: {}. Must be between 0 and 1",
            format_hsl_val(l)
        ));
    }
    if c < 0.0 {
        return Err(format!(
            "Invalid OKLCH chroma value: {}. Must be 0 or greater",
            format_hsl_val(c)
        ));
    }
    if outside_hue(h) {
        return Err(format!(
            "Invalid OKLCH hue value: {}. Must be between 0 and 359",
            format_hsl_val(h)
        ));
    }

    Ok(Oklch { l, c, h })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_6digit() {
        let rgb = parse_hex("#c08081").unwrap();
        assert_eq!(rgb.r, 192);
        assert_eq!(rgb.g, 128);
        assert_eq!(rgb.b, 129);
    }

    #[test]
    fn parse_hex_3digit() {
        let rgb = parse_hex("#f00").unwrap();
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 0);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn parse_hex_no_hash() {
        let rgb = parse_hex("ff0000").unwrap();
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 0);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn parse_hex_invalid() {
        for input in ["#invalid", "#12345", "#ff000080"] {
            assert_eq!(
                parse_hex(input).unwrap_err(),
                "Invalid hex color format. Use #111 or #111111"
            );
        }
    }

    #[test]
    fn parse_rgb_valid() {
        let rgb = parse_rgb("rgb(192, 128, 129)").unwrap();
        assert_eq!(rgb.r, 192);
        assert_eq!(rgb.g, 128);
        assert_eq!(rgb.b, 129);
    }

    #[test]
    fn parse_rgb_out_of_range() {
        let cases = [
            ("rgb(256, 0, 0)", "red"),
            ("rgb(0, 256, 0)", "green"),
            ("rgb(0, 0, 256)", "blue"),
        ];
        for (input, channel) in cases {
            assert_eq!(
                parse_rgb(input).unwrap_err(),
                format!("Invalid RGB {channel} value: 256. Must be between 0 and 255")
            );
        }
    }

    #[test]
    fn parse_hsl_valid() {
        let hsl = parse_hsl("hsl(359.06 33.68% 62.75%)").unwrap();
        assert!((hsl.h - 359.06).abs() < 0.001);
        assert!((hsl.s - 33.68).abs() < 0.001);
        assert!((hsl.l - 62.75).abs() < 0.001);
    }

    #[test]
    fn parse_lab_valid() {
        let lab = parse_lab("lab(60.10 24.90 9.63)").unwrap();
        assert!((lab.l - 60.10).abs() < 0.001);
        assert!((lab.a - 24.90).abs() < 0.001);
        assert!((lab.b - 9.63).abs() < 0.001);
    }

    #[test]
    fn parse_lch_valid() {
        let lch = parse_lch("lch(60.10 26.70 21.15)").unwrap();
        assert!((lch.l - 60.10).abs() < 0.001);
        assert!((lch.c - 26.70).abs() < 0.001);
        assert!((lch.h - 21.15).abs() < 0.001);
    }

    #[test]
    fn parse_oklch_valid() {
        let oklch = parse_oklch("oklch(0.6655 0.0797 18.38)").unwrap();
        assert!((oklch.l - 0.6655).abs() < 0.0001);
        assert!((oklch.c - 0.0797).abs() < 0.0001);
        assert!((oklch.h - 18.38).abs() < 0.01);
    }
}
