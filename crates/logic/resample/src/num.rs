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

/// A buffer that cannot exist: its length overflows, or its allocation fails
/// (Rust caps one at `isize::MAX` bytes, 2 GiB on `wasm32`). React throws a `RangeError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TooLarge;

/// An empty vector with room for `len` items.
pub(crate) fn reserved<T>(len: usize) -> Result<Vec<T>, TooLarge> {
    let mut vec = Vec::new();
    vec.try_reserve_exact(len).map_err(|_| TooLarge)?;
    Ok(vec)
}

/// Room for `extra` more items in `vec`.
pub(crate) fn grow<T>(vec: &mut Vec<T>, extra: usize) -> Result<(), TooLarge> {
    vec.try_reserve(extra).map_err(|_| TooLarge)
}

/// `len` copies of `value`.
pub(crate) fn filled<T: Clone>(len: usize, value: T) -> Result<Vec<T>, TooLarge> {
    let mut vec = reserved(len)?;
    vec.resize(len, value);
    Ok(vec)
}

/// A copy of `bytes`.
pub(crate) fn copied(bytes: &[u8]) -> Result<Vec<u8>, TooLarge> {
    let mut vec = reserved(bytes.len())?;
    vec.extend_from_slice(bytes);
    Ok(vec)
}

/// The product of `factors`, or `TooLarge` where it overflows.
pub(crate) fn product(factors: &[usize]) -> Result<usize, TooLarge> {
    factors
        .iter()
        .try_fold(1_usize, |all, &factor| all.checked_mul(factor))
        .ok_or(TooLarge)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_that_overflows_or_cannot_be_allocated_is_too_large() {
        assert_eq!(product(&[usize::MAX, 2]), Err(TooLarge));
        assert_eq!(product(&[3, 4, 5]), Ok(60));
        assert_eq!(product(&[]), Ok(1));
        assert_eq!(reserved::<u8>(usize::MAX).unwrap_err(), TooLarge);
        assert_eq!(filled(isize::MAX.unsigned_abs(), 0_u8), Err(TooLarge));
        assert_eq!(copied(&[1, 2, 3]), Ok(vec![1, 2, 3]));
        assert_eq!(filled(3, 7_u8), Ok(vec![7, 7, 7]));
        assert_eq!(reserved::<u8>(5).unwrap().capacity(), 5);
        let mut vec = vec![1_u8];
        assert_eq!(grow(&mut vec, 7), Ok(()));
        assert!(vec.capacity() >= 8);
        assert_eq!(grow(&mut vec, usize::MAX), Err(TooLarge));
    }
}
