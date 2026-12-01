//! The Lanczos-3 kernel and its per-output-index weights: `computeCoefficients`
//! in `src/utils/resample.ts` (Pillow's `precompute_coeffs`).

use std::f64::consts::PI;

use crate::num::{
    TooLarge, ceil, filled, float, fround, product, reserved, signed, trunc, unsigned,
};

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
pub(crate) fn coefficients(
    in_size: usize,
    in0: f64,
    in1: f64,
    out_size: usize,
) -> Result<Coefficients, TooLarge> {
    // Float32 subtraction, double division: Pillow's `(double)(in1 - in0) / outSize`.
    let scale = fround(in1 - in0) / float(out_size);
    let filter_scale = scale.max(1.0);
    let support = SUPPORT * filter_scale;
    let k_size = unsigned(ceil(support)) * 2 + 1;
    let inverse_filter_scale = 1.0 / filter_scale;
    let mut spans = reserved(out_size)?;
    let mut weights = filled(product(&[out_size, k_size])?, 0_i32)?;
    let mut raw = filled(k_size, 0.0_f64)?;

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

    Ok(Coefficients {
        spans,
        k_size,
        weights,
    })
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
                1_978_344, 1_978_344, 600_549, -295_331, -150_679, 66_728, 16_350, 0, 0, 0, 0, 0,
                0, -275_298, 559_811, 1_844_147, 1_844_147, 559_811, -275_298, -140_458, 62_201,
                15_241, 0, 0, 0, 0, 63_619, -143_661, -281_575, 572_575, 1_886_193, 1_886_193,
                572_575, -281_575, -143_661, 63_619, 0, 0, 0, 15_241, 62_201, -140_458, -275_298,
                559_811, 1_844_147, 1_844_147, 559_811, -275_298, 0, 0, 0, 0, 16_350, 66_728,
                -150_679, -295_331, 600_549, 1_978_344, 1_978_344, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            (10, 2.50, 9.25, 3),
            15,
            &[(0, 10), (0, 10), (1, 9)],
            &[
                -274_572, 92_302, 1_134_965, 1_856_431, 1_396_593, 312_996, -259_077, -142_614,
                46_301, 30_979, 0, 0, 0, 0, 0, 56_868, -23_737, -257_043, -80_548, 869_006,
                1_807_717, 1_646_762, 582_877, -199_641, -207_958, 0, 0, 0, 0, 0, 619, 42_505,
                18_243, -191_048, -183_407, 535_479, 1_512_852, 1_660_719, 798_341, 0, 0, 0, 0, 0,
                0,
            ],
        ),
        (
            (6, 0.00, 6.00, 9),
            7,
            &[
                (0, 3),
                (0, 4),
                (0, 5),
                (0, 5),
                (0, 6),
                (1, 5),
                (1, 5),
                (2, 4),
                (3, 3),
            ],
            &[
                4_580_609, -505_874, 119_569, 0, 0, 0, 0, 2_307_380, 2_307_380, -512_751, 92_295,
                0, 0, 0, -452_020, 4_092_970, 722_241, -183_050, 14_163, 0, 0, -179_092, 706_628,
                4_004_487, -442_248, 104_531, 0, 0, 102_578, -569_878, 2_564_452, 2_564_452,
                -569_878, 102_578, 0, 104_531, -442_248, 4_004_487, 706_628, -179_092, 0, 0,
                14_163, -183_050, 722_241, 4_092_970, -452_020, 0, 0, 92_295, -512_751, 2_307_380,
                2_307_380, 0, 0, 0, 119_569, -505_874, 4_580_609, 0, 0, 0, 0,
            ],
        ),
        (
            (1, 0.00, 1.00, 1),
            7,
            &[(0, 1)],
            &[4_194_304, 0, 0, 0, 0, 0, 0],
        ),
        (
            (12, 1.00, 11.00, 4),
            17,
            &[(0, 10), (0, 12), (0, 12), (2, 10)],
            &[
                525_382, 1_320_993, 1_536_102, 951_115, 146_777, -222_679, -130_217, 26_959,
                38_045, 1_827, 0, 0, 0, 0, 0, 0, 0, -142_493, -243_672, 160_615, 1_040_782,
                1_680_919, 1_445_531, 574_913, -121_411, -231_285, -40_694, 53_253, 17_846, 0, 0,
                0, 0, 0, 17_846, 53_253, -40_694, -231_285, -121_411, 574_913, 1_445_531,
                1_680_919, 1_040_782, 160_615, -243_672, -142_493, 0, 0, 0, 0, 0, 1_827, 38_045,
                26_959, -130_217, -222_679, 146_777, 951_115, 1_536_102, 1_320_993, 525_382, 0, 0,
                0, 0, 0, 0, 0,
            ],
        ),
        (
            (30, 0.50, 30.00, 2),
            91,
            &[(0, 30), (0, 30)],
            &[
                178_858, 204_627, 228_388, 249_388, 266_948, 280_489, 289_562, 293_863, 293_246,
                287_732, 277_507, 262_914, 244_436, 222_678, 198_343, 172_195, 145_036, 117_667,
                90_859, 65_326, 41_693, 20_480, 2_086, -13_222, -25_311, -34_179, -39_946, -42_840,
                -43_177, -41_344, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -40_772, -43_603, -44_423, -42_812, -38_405,
                -30_921, -20_180, -6_119, 11_193, 31_550, 54_611, 79_903, 106_835, 134_718,
                162_788, 190_232, 216_227, 239_963, 260_684, 277_717, 290_500, 298_607, 301_765,
                299_867, 292_979, 281_331, 265_312, 245_454, 222_403, 196_899, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            (3, 0.00, 3.00, 3),
            7,
            &[(0, 3), (0, 3), (0, 3)],
            &[
                4_194_304, 0, 0, 0, 0, 0, 0, 0, 4_194_304, 0, 0, 0, 0, 0, 0, 0, 4_194_304, 0, 0, 0,
                0,
            ],
        ),
    ];

    #[test]
    fn gives_the_taps_and_weights_react_gives() {
        for ((in_size, in0, in1, out_size), k_size, spans, weights) in REACT {
            let taps = coefficients(*in_size, *in0, *in1, *out_size).unwrap();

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
