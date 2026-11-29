//! Conversions from [`Rgb`] to the other formats, with the way back in
//! `to_rgb`.

mod to_rgb;

use crate::parse::{Hsl, Lab, Lch, Oklch, Rgb};

pub use to_rgb::{hsl_to_rgb, lab_to_rgb, lch_to_rgb, oklch_to_rgb};

// --- Helper functions ---

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.min(max).max(min)
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn lab_f(t: f64) -> f64 {
    if t > 0.008_856 {
        t.cbrt()
    } else {
        (t * 903.3 + 16.0) / 116.0
    }
}

/// Chroma, and hue in degrees from 0 up to 360.
fn polar(a: f64, b: f64) -> (f64, f64) {
    let chroma = (a * a + b * b).sqrt();
    let mut hue = b.atan2(a).to_degrees();
    if hue < 0.0 {
        hue += 360.0;
    }
    (chroma, hue)
}

// D65 white point, whose Y is 1
const D65_X: f64 = 0.95047;
const D65_Z: f64 = 1.08883;

// --- RGB to other formats ---

pub fn rgb_to_hex(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b)
}

#[expect(
    clippy::many_single_char_names,
    reason = "the one-letter names are the channels of the color spaces"
)]
pub fn rgb_to_hsl(rgb: Rgb) -> Hsl {
    let r = f64::from(rgb.r) / 255.0;
    let g = f64::from(rgb.g) / 255.0;
    let b = f64::from(rgb.b) / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let mut h = 0.0;
    let mut s = 0.0;
    let l = f64::midpoint(max, min);

    // The channels are compared as bytes: their floats differ exactly when
    // the bytes do.
    let max_byte = rgb.r.max(rgb.g).max(rgb.b);
    if max_byte != rgb.r.min(rgb.g).min(rgb.b) {
        let d = max - min;
        s = if l <= 0.5 {
            d / (max + min)
        } else {
            d / (2.0 - max - min)
        };

        if rgb.b == max_byte {
            h = (r - g) / d + 4.0;
        } else if rgb.g == max_byte {
            h = (b - r) / d + 2.0;
        } else {
            h = ((g - b) / d).rem_euclid(6.0);
        }
        h /= 6.0;
    }

    // `h` is from 0 up to 1. Adding a turn and taking it off again can change
    // the last bits, so it stays.
    let hue = (h * 360.0 + 360.0) % 360.0;

    Hsl {
        h: hue,
        s: clamp(s * 100.0, 0.0, 100.0),
        l: clamp(l * 100.0, 0.0, 100.0),
    }
}

fn rgb_to_xyz(rgb: Rgb) -> (f64, f64, f64) {
    let lr = srgb_to_linear(f64::from(rgb.r) / 255.0);
    let lg = srgb_to_linear(f64::from(rgb.g) / 255.0);
    let lb = srgb_to_linear(f64::from(rgb.b) / 255.0);

    let x = lr * 0.412_456_4 + lg * 0.357_576_1 + lb * 0.180_437_5;
    let y = lr * 0.212_672_9 + lg * 0.715_152_2 + lb * 0.072_175;
    let z = lr * 0.019_333_9 + lg * 0.119_192 + lb * 0.950_304_1;

    (x, y, z)
}

pub fn rgb_to_lab(rgb: Rgb) -> Lab {
    let (x, y, z) = rgb_to_xyz(rgb);

    let xn = x / D65_X;
    let zn = z / D65_Z;

    let fx = lab_f(xn);
    let fy = lab_f(y);
    let fz = lab_f(zn);

    Lab {
        l: 116.0 * fy - 16.0,
        a: 500.0 * (fx - fy),
        b: 200.0 * (fy - fz),
    }
}

pub fn rgb_to_lch(rgb: Rgb) -> Lch {
    let lab = rgb_to_lab(rgb);
    let (c, h) = polar(lab.a, lab.b);
    Lch { l: lab.l, c, h }
}

#[expect(
    clippy::many_single_char_names,
    reason = "the one-letter names are the channels of the color spaces"
)]
pub fn rgb_to_oklch(rgb: Rgb) -> Oklch {
    let lr = srgb_to_linear(f64::from(rgb.r) / 255.0);
    let lg = srgb_to_linear(f64::from(rgb.g) / 255.0);
    let lb = srgb_to_linear(f64::from(rgb.b) / 255.0);

    // Linear RGB to LMS
    let l_ = 0.412_221_470_8 * lr + 0.536_332_536_3 * lg + 0.051_445_992_9 * lb;
    let m_ = 0.211_903_498_2 * lr + 0.680_699_545_1 * lg + 0.107_396_956_6 * lb;
    let s_ = 0.088_302_461_9 * lr + 0.281_718_837_6 * lg + 0.629_978_700_5 * lb;

    let l = l_.cbrt();
    let m = m_.cbrt();
    let s = s_.cbrt();

    // OKLab
    let ok_l = 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s;
    let ok_a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
    let ok_b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;

    // OKLab -> OKLCH
    let (c, h) = polar(ok_a, ok_b);

    Oklch { l: ok_l, c, h }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_to_hex() {
        assert_eq!(
            rgb_to_hex(Rgb {
                r: 192,
                g: 128,
                b: 129
            }),
            "#c08081"
        );
        assert_eq!(rgb_to_hex(Rgb { r: 0, g: 0, b: 0 }), "#000000");
        assert_eq!(
            rgb_to_hex(Rgb {
                r: 255,
                g: 255,
                b: 255
            }),
            "#ffffff"
        );
        assert_eq!(rgb_to_hex(Rgb { r: 255, g: 0, b: 0 }), "#ff0000");
    }

    #[test]
    fn test_rgb_to_hsl_example() {
        let hsl = rgb_to_hsl(Rgb {
            r: 192,
            g: 128,
            b: 129,
        });
        assert!((hsl.h - 359.06).abs() < 0.01, "h: {}", hsl.h);
        assert!((hsl.s - 33.68).abs() < 0.01, "s: {}", hsl.s);
        assert!((hsl.l - 62.75).abs() < 0.01, "l: {}", hsl.l);
    }

    #[test]
    fn test_rgb_to_lab_example() {
        let lab = rgb_to_lab(Rgb {
            r: 192,
            g: 128,
            b: 129,
        });
        assert!((lab.l - 60.10).abs() < 0.01, "l: {}", lab.l);
        assert!((lab.a - 24.90).abs() < 0.01, "a: {}", lab.a);
        assert!((lab.b - 9.63).abs() < 0.01, "b: {}", lab.b);
    }

    #[test]
    fn test_rgb_to_lch_example() {
        let lch = rgb_to_lch(Rgb {
            r: 192,
            g: 128,
            b: 129,
        });
        assert!((lch.l - 60.10).abs() < 0.01, "l: {}", lch.l);
        assert!((lch.c - 26.70).abs() < 0.01, "c: {}", lch.c);
        assert!((lch.h - 21.15).abs() < 0.01, "h: {}", lch.h);
    }

    #[test]
    fn test_rgb_to_oklch_example() {
        let oklch = rgb_to_oklch(Rgb {
            r: 192,
            g: 128,
            b: 129,
        });
        assert!((oklch.l - 0.6655).abs() < 0.001, "l: {}", oklch.l);
        assert!((oklch.c - 0.0797).abs() < 0.001, "c: {}", oklch.c);
        assert!((oklch.h - 18.38).abs() < 0.1, "h: {}", oklch.h);
    }

    // At a threshold the two branches nearly agree, so these compare bits. No
    // channel byte lands on one.
    #[test]
    fn srgb_to_linear_is_straight_up_to_its_threshold() {
        let straight = 0.040_45_f64 / 12.92;
        assert_eq!(srgb_to_linear(0.040_45).to_bits(), straight.to_bits());
    }

    #[test]
    fn lab_f_is_straight_up_to_its_threshold() {
        let straight = (0.008_856_f64 * 903.3 + 16.0) / 116.0;
        assert_eq!(lab_f(0.008_856).to_bits(), straight.to_bits());
    }

    #[test]
    fn polar_hue_runs_from_zero_up_to_360() {
        let cases = [
            ((1.0, 0.0), 0.0_f64),
            ((0.0, 1.0), 90.0),
            ((-1.0, 0.0), 180.0),
            ((0.0, -1.0), 270.0),
        ];
        for ((a, b), hue) in cases {
            let (chroma, actual) = polar(a, b);
            assert_eq!(
                [chroma, actual].map(f64::to_bits),
                [1.0, hue].map(f64::to_bits)
            );
        }
    }

    #[test]
    fn clamp_turns_nan_into_the_maximum() {
        assert_eq!(clamp(f64::NAN, 0.0, 1.0).to_bits(), 1.0_f64.to_bits());
    }
}
