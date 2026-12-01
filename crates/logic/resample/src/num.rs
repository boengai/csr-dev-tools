//! The few number conversions the port needs, each named for the JavaScript
//! operation it stands for, so the casts clippy would flag live in one place.

/// `Math.fround`: the nearest `f32`, as a double. Pillow holds box edges as C floats.
#[expect(
    clippy::cast_possible_truncation,
    reason = "rounding to f32 is the point"
)]
pub(crate) fn fround(x: f64) -> f64 {
    f64::from(x as f32)
}

/// `Math.trunc`, into an integer. Saturates where JavaScript would keep a huge
/// double, which no pixel size reaches.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a float to an integer is the point; `as` saturates"
)]
pub(crate) fn trunc(x: f64) -> i64 {
    x.trunc() as i64
}

/// `Math.ceil`, into an integer.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a float to an integer is the point; `as` saturates"
)]
pub(crate) fn ceil(x: f64) -> i64 {
    x.ceil() as i64
}

/// `Math.round`: halves go toward +infinity, where `f64::round` takes them away from zero.
pub(crate) fn round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// An index or count as a double. Exact below 2^53, far above any image.
#[expect(
    clippy::cast_precision_loss,
    reason = "image sizes stay far below 2^53"
)]
pub(crate) fn float(n: usize) -> f64 {
    n as f64
}

/// An index or count as a signed integer.
#[expect(
    clippy::cast_possible_wrap,
    reason = "image sizes stay far below i64::MAX"
)]
pub(crate) fn signed(n: usize) -> i64 {
    n as i64
}

/// A signed count as an index; `0` when negative, as a JavaScript loop over it would not run.
pub(crate) fn unsigned(n: i64) -> usize {
    usize::try_from(n).unwrap_or(0)
}

/// What assigning to a `Uint8ClampedArray` stores, for an integer.
pub(crate) fn clamp_u8(n: i64) -> u8 {
    u8::try_from(n.clamp(0, 255)).unwrap_or(u8::MAX)
}
