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
            weights[xx * k_size + x] = (w * ONE + 0.5_f64.copysign(w)).trunc() as i32;
        }
        spans.push(Span { first, count });
    }

    Coefficients {
        spans,
        k_size,
        weights,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Vector = (
        (usize, f64, f64, usize),
        usize,
        &'static [(usize, usize)],
        &'static [i32],
    );

    /// `computeCoefficients` of `src/utils/resample.ts`, run in Node:
    /// `((in_size, in0, in1, out_size), k_size, (first, count) per output, weights)`.
    const REACT: &[Vector] = &[
        (
            (10, 0.00, 10.00, 5),
            13,
            &[(0, 7), (0, 9), (0, 10), (1, 9), (3, 7)],
            &[
                1978344, 1978344, 600549, -295331, -150679, 66728, 16350, 0, 0, 0, 0, 0, 0,
                -275298, 559811, 1844147, 1844147, 559811, -275298, -140458, 62201, 15241, 0, 0, 0,
                0, 63619, -143661, -281575, 572575, 1886193, 1886193, 572575, -281575, -143661,
                63619, 0, 0, 0, 15241, 62201, -140458, -275298, 559811, 1844147, 1844147, 559811,
                -275298, 0, 0, 0, 0, 16350, 66728, -150679, -295331, 600549, 1978344, 1978344, 0,
                0, 0, 0, 0, 0,
            ],
        ),
        (
            (10, 2.50, 9.25, 3),
            15,
            &[(0, 10), (0, 10), (1, 9)],
            &[
                -274572, 92302, 1134965, 1856431, 1396593, 312996, -259077, -142614, 46301, 30979,
                0, 0, 0, 0, 0, 56868, -23737, -257043, -80548, 869006, 1807717, 1646762, 582877,
                -199641, -207958, 0, 0, 0, 0, 0, 619, 42505, 18243, -191048, -183407, 535479,
                1512852, 1660719, 798341, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            (8, 0.00, 8.00, 16),
            7,
            &[
                (0, 3),
                (0, 4),
                (0, 4),
                (0, 5),
                (0, 5),
                (0, 6),
                (0, 6),
                (1, 6),
                (1, 6),
                (2, 6),
                (2, 6),
                (3, 5),
                (3, 5),
                (4, 4),
                (4, 4),
                (5, 3),
            ],
            &[
                4742290, -707939, 159953, 0, 0, 0, 0, 3394380, 1030402, -258531, 28053, 0, 0, 0,
                1071733, 3530535, -527045, 119081, 0, 0, 0, -576350, 3860810, 1171992, -294056,
                31908, 0, 0, -287321, 1145150, 3772386, -563149, 127239, 0, 0, 126300, -558994,
                3744552, 1136701, -285201, 30947, 0, 30947, -285201, 1136701, 3744552, -558994,
                126300, 0, 126300, -558994, 3744552, 1136701, -285201, 30947, 0, 30947, -285201,
                1136701, 3744552, -558994, 126300, 0, 126300, -558994, 3744552, 1136701, -285201,
                30947, 0, 30947, -285201, 1136701, 3744552, -558994, 126300, 0, 127239, -563149,
                3772386, 1145150, -287321, 0, 0, 31908, -294056, 1171992, 3860810, -576350, 0, 0,
                119081, -527045, 3530535, 1071733, 0, 0, 0, 28053, -258531, 1030402, 3394380, 0, 0,
                0, 159953, -707939, 4742290, 0, 0, 0, 0,
            ],
        ),
        (
            (1, 0.00, 1.00, 1),
            7,
            &[(0, 1)],
            &[4194304, 0, 0, 0, 0, 0, 0],
        ),
        (
            (12, 1.00, 11.00, 4),
            17,
            &[(0, 10), (0, 12), (0, 12), (2, 10)],
            &[
                525382, 1320993, 1536102, 951115, 146777, -222679, -130217, 26959, 38045, 1827, 0,
                0, 0, 0, 0, 0, 0, -142493, -243672, 160615, 1040782, 1680919, 1445531, 574913,
                -121411, -231285, -40694, 53253, 17846, 0, 0, 0, 0, 0, 17846, 53253, -40694,
                -231285, -121411, 574913, 1445531, 1680919, 1040782, 160615, -243672, -142493, 0,
                0, 0, 0, 0, 1827, 38045, 26959, -130217, -222679, 146777, 951115, 1536102, 1320993,
                525382, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            (30, 0.50, 30.00, 2),
            91,
            &[(0, 30), (0, 30)],
            &[
                178858, 204627, 228388, 249388, 266948, 280489, 289562, 293863, 293246, 287732,
                277507, 262914, 244436, 222678, 198343, 172195, 145036, 117667, 90859, 65326,
                41693, 20480, 2086, -13222, -25311, -34179, -39946, -42840, -43177, -41344, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, -40772, -43603, -44423, -42812, -38405, -30921, -20180, -6119, 11193,
                31550, 54611, 79903, 106835, 134718, 162788, 190232, 216227, 239963, 260684,
                277717, 290500, 298607, 301765, 299867, 292979, 281331, 265312, 245454, 222403,
                196899, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            (40, 0.00, 40.00, 40),
            7,
            &[
                (0, 4),
                (0, 5),
                (0, 6),
                (1, 6),
                (2, 6),
                (3, 6),
                (4, 6),
                (5, 6),
                (6, 6),
                (7, 6),
                (8, 6),
                (9, 6),
                (10, 6),
                (11, 6),
                (12, 6),
                (13, 6),
                (14, 6),
                (15, 6),
                (16, 6),
                (17, 6),
                (18, 6),
                (19, 6),
                (20, 6),
                (21, 6),
                (22, 6),
                (23, 6),
                (24, 6),
                (25, 6),
                (26, 6),
                (27, 6),
                (28, 6),
                (29, 6),
                (30, 6),
                (31, 6),
                (32, 6),
                (33, 6),
                (34, 6),
                (35, 5),
                (36, 4),
                (37, 3),
            ],
            &[
                4194304, 0, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0,
                0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0, 4194304, 0, 0, 0, 0, 0, 0,
                4194304, 0, 0, 0, 0,
            ],
        ),
    ];

    #[test]
    fn gives_the_taps_and_weights_react_gives() {
        for ((in_size, in0, in1, out_size), k_size, spans, weights) in REACT {
            let taps = coefficients(*in_size, *in0, *in1, *out_size);

            let got: Vec<_> = taps.spans.iter().map(|s| (s.first, s.count)).collect();
            assert_eq!(got, *spans, "{in_size} {in0} {in1} {out_size}");
            assert_eq!(taps.k_size, *k_size);
            assert_eq!(taps.weights, *weights, "{in_size} {in0} {in1} {out_size}");
        }
    }

    #[test]
    fn the_kernel_is_zero_outside_its_support_and_one_at_the_centre() {
        assert!((kernel(0.0) - 1.0).abs() < f64::EPSILON);
        assert!(kernel(3.0).abs() < f64::EPSILON);
        assert!(kernel(-3.5).abs() < f64::EPSILON);
        assert!(kernel(f64::NAN).abs() < f64::EPSILON);
        assert!(kernel(1.0).abs() < 1e-15);
        assert!(kernel(-2.999) != 0.0);
        assert!(kernel(-3.0) != 0.0);
    }
}
