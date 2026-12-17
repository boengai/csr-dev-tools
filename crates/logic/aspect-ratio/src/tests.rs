//! `main`'s `src/utils/aspect-ratio.spec.ts`, case for case, and what the
//! corpus in `tests/javascript.rs` does not name.

use super::*;

pub(super) fn ratio(w: f64, h: f64) -> Ratio {
    Ratio { w, h }
}

mod dimension;
mod numbers;
mod parse;
mod simplify;
mod solving;
