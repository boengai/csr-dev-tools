//! The note beside the selects, `main`'s `{originalSize} B → {resultSize} B
//! ({savings}% savings)`: the bytes of the source and of the result, and the
//! share the result is smaller by (a negative share when it grew).

/// The note for a source and what it made. `main` shows it only for a result
/// that is not empty, and the shell does the same; a source of no bytes saves
/// `0`, as `main`'s does.
pub(crate) fn note(source: &str, result: &str) -> String {
    let (original, made) = (source.len(), result.len());
    let savings = if original > 0 {
        to_fixed_1((1.0 - bytes(made) / bytes(original)) * 100.0)
    } else {
        "0".to_owned()
    };
    format!("{original} B → {made} B ({savings}% savings)")
}

/// A byte count as JavaScript's number. A page holds under 4 GB, so the count
/// is exact.
fn bytes(count: usize) -> f64 {
    u32::try_from(count).map_or(f64::from(u32::MAX), f64::from)
}

/// JavaScript's `toFixed(1)`. It differs from Rust's `{:.1}` only on a tie, a
/// number exactly between two tenths (`12.25`): JavaScript takes the larger
/// magnitude, Rust the even digit. A tie is a number of whole quarters that is
/// odd, which doubles and quadruples exactly.
fn to_fixed_1(share: f64) -> String {
    let quarters = share * 4.0;
    if quarters.fract() == 0.0 && quarters.abs() % 2.0 > 0.5 {
        let away = (share.abs() * 10.0).ceil() / 10.0;
        return format!("{:.1}", away.copysign(share));
    }
    format!("{share:.1}")
}

#[cfg(test)]
mod tests;
