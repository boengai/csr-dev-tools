//! Conversions from the other formats back to [`Rgb`].

use super::clamp;
use crate::parse::{Hsl, Lab, Lch, Oklch, Rgb};

// --- Helper functions ---

fn linear_to_srgb(c: f64) -> f64 {
    let abs_c = c.abs();
    if abs_c > 0.003_130_8 {
        c.signum() * (1.055 * abs_c.powf(1.0 / 2.4) - 0.055)
    } else {
        12.92 * c
    }
}

fn gamma_correction(c: f64) -> f64 {
    if c > 0.003_130_8 {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    } else {
        12.92 * c
    }
}

fn f_inverse(t: f64, delta: f64, delta_squared: f64) -> f64 {
    // At `delta` itself the two branches give the same bits.
    if t <= delta {
        3.0 * delta_squared * (t - 4.0 / 29.0)
    } else {
        t * t * t
    }
}

/// A channel from 0 to 255, rounded. The cast saturates, and NaN becomes 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "hsl_to_rgb does not clamp first, so the saturating cast is part of the conversion"
)]
fn byte(channel: f64) -> u8 {
    channel.round() as u8
}

/// The a and b of a chroma and a hue in degrees.
fn cartesian(chroma: f64, hue: f64) -> (f64, f64) {
    let radians = hue.to_radians();
    (chroma * radians.cos(), chroma * radians.sin())
}

// --- Other formats to RGB ---

#[expect(
    clippy::many_single_char_names,
    reason = "the one-letter names are the channels of the color spaces"
)]
pub fn hsl_to_rgb(hsl: Hsl) -> Rgb {
    let h = hsl.h % 360.0;
    let s = hsl.s / 100.0;
    let l = hsl.l / 100.0;

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;

    let (r1, g1, b1) = if (0.0..60.0).contains(&h) {
        (c, x, 0.0)
    } else if (60.0..120.0).contains(&h) {
        (x, c, 0.0)
    } else if (120.0..180.0).contains(&h) {
        (0.0, c, x)
    } else if (180.0..240.0).contains(&h) {
        (0.0, x, c)
    } else if (240.0..300.0).contains(&h) {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    Rgb {
        r: byte((r1 + m) * 255.0),
        g: byte((g1 + m) * 255.0),
        b: byte((b1 + m) * 255.0),
    }
}

#[expect(
    clippy::many_single_char_names,
    reason = "the one-letter names are the channels of the color spaces"
)]
pub fn lab_to_rgb(lab: Lab) -> Rgb {
    let mut y = (lab.l + 16.0) / 116.0;
    let mut x = lab.a / 500.0 + y;
    let mut z = y - lab.b / 200.0;

    let delta = 6.0 / 29.0;
    let delta_squared = delta * delta;

    x = f_inverse(x, delta, delta_squared);
    y = f_inverse(y, delta, delta_squared);
    z = f_inverse(z, delta, delta_squared);

    // Scale by D65
    x *= 95.047;
    y *= 100.0;
    z *= 108.883;

    // Convert XYZ to RGB
    x /= 100.0;
    y /= 100.0;
    z /= 100.0;

    let mut r = x * 3.2406 + y * -1.5372 + z * -0.4986;
    let mut g = x * -0.9689 + y * 1.8758 + z * 0.0415;
    let mut b = x * 0.0557 + y * -0.204 + z * 1.057;

    r = gamma_correction(r);
    g = gamma_correction(g);
    b = gamma_correction(b);

    r = clamp(r, 0.0, 1.0) * 255.0;
    g = clamp(g, 0.0, 1.0) * 255.0;
    b = clamp(b, 0.0, 1.0) * 255.0;

    Rgb {
        r: byte(r),
        g: byte(g),
        b: byte(b),
    }
}

pub fn lch_to_rgb(lch: Lch) -> Rgb {
    let (a, b) = cartesian(lch.c, lch.h);
    lab_to_rgb(Lab { l: lch.l, a, b })
}

pub fn oklch_to_rgb(oklch: Oklch) -> Rgb {
    let (a, b_oklab) = cartesian(oklch.c, oklch.h);

    // OKLab -> LMS (cubed)
    let l_ = oklch.l + 0.396_337_777_4 * a + 0.215_803_757_3 * b_oklab;
    let m_ = oklch.l - 0.105_561_345_8 * a - 0.063_854_172_8 * b_oklab;
    let s_ = oklch.l - 0.089_484_177_5 * a - 1.291_485_548 * b_oklab;

    let l3 = l_ * l_ * l_;
    let m3 = m_ * m_ * m_;
    let s3 = s_ * s_ * s_;

    let r_lin = 4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3;
    let g_lin = -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3;
    let b_lin = -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701 * s3;

    let mut r = linear_to_srgb(r_lin);
    let mut g = linear_to_srgb(g_lin);
    let mut b = linear_to_srgb(b_lin);

    r = clamp(r, 0.0, 1.0) * 255.0;
    g = clamp(g, 0.0, 1.0) * 255.0;
    b = clamp(b, 0.0, 1.0) * 255.0;

    Rgb {
        r: byte(r),
        g: byte(g),
        b: byte(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hsl_to_rgb_pure_red() {
        let rgb = hsl_to_rgb(Hsl {
            h: 0.0,
            s: 100.0,
            l: 50.0,
        });
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 0);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn test_hsl_to_rgb_pure_green() {
        let rgb = hsl_to_rgb(Hsl {
            h: 120.0,
            s: 100.0,
            l: 50.0,
        });
        assert_eq!(rgb.r, 0);
        assert_eq!(rgb.g, 255);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn test_lab_to_rgb_black() {
        let rgb = lab_to_rgb(Lab {
            l: 0.0,
            a: 0.0,
            b: 0.0,
        });
        assert_eq!(rgb.r, 0);
        assert_eq!(rgb.g, 0);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn test_lab_to_rgb_white() {
        let rgb = lab_to_rgb(Lab {
            l: 100.0,
            a: 0.0,
            b: 0.0,
        });
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 255);
        assert_eq!(rgb.b, 255);
    }

    #[test]
    fn test_lch_to_rgb_black() {
        let rgb = lch_to_rgb(Lch {
            l: 0.0,
            c: 0.0,
            h: 0.0,
        });
        assert_eq!(rgb.r, 0);
        assert_eq!(rgb.g, 0);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn test_oklch_to_rgb_black() {
        let rgb = oklch_to_rgb(Oklch {
            l: 0.0,
            c: 0.0,
            h: 0.0,
        });
        assert_eq!(rgb.r, 0);
        assert_eq!(rgb.g, 0);
        assert_eq!(rgb.b, 0);
    }

    #[test]
    fn test_oklch_to_rgb_white() {
        let rgb = oklch_to_rgb(Oklch {
            l: 1.0,
            c: 0.0,
            h: 0.0,
        });
        assert_eq!(rgb.r, 255);
        assert_eq!(rgb.g, 255);
        assert_eq!(rgb.b, 255);
    }

    // At a threshold the two branches nearly agree, so these compare bits.
    #[test]
    fn both_gammas_are_straight_up_to_their_threshold() {
        let straight = (12.92 * 0.003_130_8_f64).to_bits();
        assert_eq!(linear_to_srgb(0.003_130_8).to_bits(), straight);
        assert_eq!(gamma_correction(0.003_130_8).to_bits(), straight);
    }

    #[test]
    fn linear_to_srgb_mirrors_negative_values() {
        let curve = 1.055 * 0.5_f64.powf(1.0 / 2.4) - 0.055;
        assert_eq!(linear_to_srgb(0.5).to_bits(), curve.to_bits());
        assert_eq!(linear_to_srgb(-0.5).to_bits(), (-curve).to_bits());
    }

    #[test]
    fn f_inverse_is_straight_up_to_delta() {
        let delta: f64 = 6.0 / 29.0;
        let squared = delta * delta;
        let straight = 3.0 * squared * (delta - 4.0 / 29.0);
        assert_eq!(
            f_inverse(delta, delta, squared).to_bits(),
            straight.to_bits()
        );
    }
}
