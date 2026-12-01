//! The Lanczos-3 kernel and its per-output-index weights: `computeCoefficients`
//! in `src/utils/resample.ts` (Pillow's `precompute_coeffs`).

use std::f64::consts::PI;

use crate::num::{ceil, float, fround, signed, trunc, unsigned};

const SUPPORT: f64 = 3.0;
pub(crate) const PRECISION_BITS: u32 = 22;
/// 1.0 in the 22-bit fixed point of the weights.
const ONE: f64 = 4_194_304.0; // 2^PRECISION_BITS
/// The accumulators start here, so the final shift rounds.
pub(crate) const HALF: i64 = 1 << (PRECISION_BITS - 1);
/// An accumulator at or over this clips to 255.
pub(crate) const OVERFLOW: i64 = 256 << PRECISION_BITS;

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    let px = x * PI;
    px.sin() / px
}

fn kernel(x: f64) -> f64 {
    if (-SUPPORT..SUPPORT).contains(&x) {
        sinc(x) * sinc(x / SUPPORT)
    } else {
        0.0
    }
}

/// The source taps of one output index: from `first`, `count` of them, with
/// their weights at `index * Coefficients::k_size` in `weights`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Span {
    pub(crate) first: usize,
    pub(crate) count: usize,
}

pub(crate) struct Coefficients {
    pub(crate) spans: Vec<Span>,
    pub(crate) k_size: usize,
    pub(crate) weights: Vec<i32>,
}

/// For each of `out_size` output indices along one axis, its taps and
/// fixed-point weights. Spans source `[in0, in1)` of `in_size` pixels, which
/// Pillow holds as C floats.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a weight is a few million at most, far inside i32"
)]
pub(crate) fn coefficients(in_size: usize, in0: f64, in1: f64, out_size: usize) -> Coefficients {
    // Float32 subtraction, double division: Pillow's `(double)(in1 - in0) / outSize`.
    let scale = fround(in1 - in0) / float(out_size);
    let filter_scale = scale.max(1.0);
    let support = SUPPORT * filter_scale;
    let k_size = unsigned(ceil(support)) * 2 + 1;
    let inverse_filter_scale = 1.0 / filter_scale;
    let mut spans = Vec::with_capacity(out_size);
    let mut weights = vec![0_i32; out_size * k_size];
    let mut raw = vec![0.0_f64; k_size];

    for xx in 0..out_size {
        let center = in0 + (float(xx) + 0.5) * scale;
        let first = trunc(center - support + 0.5).max(0);
        let count = unsigned(trunc(center + support + 0.5).min(signed(in_size)) - first);
        let first = unsigned(first);

        let mut total = 0.0;
        for (x, slot) in raw.iter_mut().enumerate().take(count) {
            let w = kernel((float(x + first) - center + 0.5) * inverse_filter_scale);
            *slot = w;
            total += w;
        }
        for (x, &raw_weight) in raw.iter().enumerate().take(count) {
            let w = if total == 0.0 {
                raw_weight
            } else {
                raw_weight / total
            };
            // Round half away from zero, then truncate: Pillow's `(int)(w * ONE ± 0.5)`.
            weights[xx * k_size + x] = if w < 0.0 {
                (w * ONE - 0.5).trunc() as i32
            } else {
                (w * ONE + 0.5).trunc() as i32
            };
        }
        spans.push(Span { first, count });
    }

    Coefficients {
        spans,
        k_size,
        weights,
    }
}
