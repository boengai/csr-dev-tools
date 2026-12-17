//! Every case of `main`'s `src/utils/gradient.spec.ts`, and what the handlers
//! of `GradientGenerator.tsx` do to the state. The differential test against
//! `main`'s own function is `tests/javascript.rs`.

use super::*;

/// `{ color, position }`, with the id its place in the list gives it.
fn stops(list: &[(&str, f64)]) -> Vec<Stop> {
    (0..)
        .zip(list)
        .map(|(id, (color, position))| Stop {
            id,
            color: (*color).to_owned(),
            position: *position,
        })
        .collect()
}

fn red_blue() -> Vec<Stop> {
    stops(&[("#ff0000", 0.0), ("#0000ff", 100.0)])
}

fn black_white() -> Vec<Stop> {
    stops(&[("#000", 0.0), ("#fff", 100.0)])
}

mod angle;
mod css;
mod kinds;
mod numbers;
mod stop_list;
