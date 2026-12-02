//! `Number(value.toFixed(6))`, which `main`'s `pxToRem` and `remToPx` end on.
//!
//! `toFixed` takes the `n` whose `n / 10^6` is nearest the number and, of two
//! that are as near, the larger. Rust's `{:.6}` rounds a half to the even one
//! instead, and only an exact half differs.

/// The number as `toFixed(6)` rounds it, read back. A number that is not
/// finite, or is 1e21 or more, comes back as it is, as `toFixed` gives its own
/// text: the text Rust writes for each reads back as the same number.
pub fn round_to_micro(value: f64) -> f64 {
    // `toFixed` writes no sign for a zero, so `-0` comes back as `0`; a tiny
    // number below zero keeps its sign.
    if value == 0.0 {
        return 0.0;
    }
    let size = value.abs();
    // A float is a whole number of 128ths when it has at most 7 binary
    // places, and an odd one of them has 7 decimal places, the last a 5: a
    // half at the 6th. Scaling by a power of two loses nothing.
    let scaled = size * 128.0;
    if scaled.fract() == 0.0 && scaled % 2.0 > 0.0 {
        return round_half_up(size).copysign(value);
    }
    format!("{value:.6}").parse().unwrap_or(f64::NAN)
}

/// `size`, which is exactly a half at the 6th decimal place, with that half
/// rounded up.
fn round_half_up(size: f64) -> f64 {
    let seven_places: u128 = format!("{size:.7}")
        .replace('.', "")
        .parse()
        .unwrap_or_default();
    let micros = seven_places / 10 + 1;
    format!("{}.{:06}", micros / 1_000_000, micros % 1_000_000)
        .parse()
        .unwrap_or(f64::NAN)
}
