mod drag;
mod gesture;
mod layout;
mod render;

use super::layout::Rect;

/// Six cards of 100 by 100 in two rows of three, 10 apart: card `n` is in row
/// `n / 3` and column `n % 3`.
pub(super) fn six() -> Vec<Rect> {
    (0..6)
        .map(|n| Rect {
            left: f64::from(n % 3) * 110.0,
            top: f64::from(n / 3) * 110.0,
            width: 100.0,
            height: 100.0,
        })
        .collect()
}

pub(super) fn ids(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("c{n}")).collect()
}
