//! The two separable passes and their order: `resampleHorizontal`,
//! `resampleVertical` and `lanczos` in `src/utils/resample.ts` (Pillow's
//! `ImagingResampleInner`).

use crate::kernel::{Coefficients, HALF, OVERFLOW, PRECISION_BITS, coefficients};
use crate::num::{TooLarge, clamp_u8, copied, filled, fround, product, signed, unsigned};

/// A fixed-point accumulator, seeded with `HALF`, as a rounded, clamped byte.
fn clip8(sum: i64) -> u8 {
    if sum <= 0 {
        0
    } else if sum >= OVERFLOW {
        u8::MAX
    } else {
        clamp_u8(sum >> PRECISION_BITS)
    }
}

/// Resamples source rows `[first_row, first_row + row_count)` of `pixels`,
/// `pixels_width` wide, to `out_width` columns.
fn horizontal(
    pixels: &[u8],
    pixels_width: usize,
    first_row: usize,
    row_count: usize,
    out_width: usize,
    taps: &Coefficients,
) -> Result<Vec<u8>, TooLarge> {
    let mut out = filled(product(&[out_width, row_count, 4])?, 0_u8)?;
    for y in 0..row_count {
        let row = (first_row + y) * pixels_width * 4;
        for (xx, span) in taps.spans.iter().enumerate() {
            let weights = &taps.weights[xx * taps.k_size..][..span.count];
            let mut sums = [HALF; 4];
            for (x, &w) in weights.iter().enumerate() {
                let i = row + (span.first + x) * 4;
                for (sum, &byte) in sums.iter_mut().zip(&pixels[i..i + 4]) {
                    *sum += i64::from(byte) * i64::from(w);
                }
            }
            let o = (y * out_width + xx) * 4;
            for (slot, sum) in out[o..o + 4].iter_mut().zip(sums) {
                *slot = clip8(sum);
            }
        }
    }
    Ok(out)
}

/// Resamples to as many rows as `taps` has spans; `row_offset` is the source
/// row `pixels` starts at.
fn vertical(
    pixels: &[u8],
    pixels_width: usize,
    row_offset: usize,
    taps: &Coefficients,
) -> Result<Vec<u8>, TooLarge> {
    let stride = pixels_width * 4;
    let mut out = filled(product(&[stride, taps.spans.len()])?, 0_u8)?;
    let mut sums = filled(stride, 0_i64)?;
    for (yy, span) in taps.spans.iter().enumerate() {
        let first = span.first - row_offset;
        let weights = &taps.weights[yy * taps.k_size..][..span.count];
        sums.fill(HALF);
        // Row-at-a-time accumulation keeps the reads sequential.
        for (y, &w) in weights.iter().enumerate() {
            let row = &pixels[(first + y) * stride..][..stride];
            for (sum, &byte) in sums.iter_mut().zip(row) {
                *sum += i64::from(byte) * i64::from(w);
            }
        }
        for (slot, &sum) in out[yy * stride..][..stride].iter_mut().zip(&sums) {
            *slot = clip8(sum);
        }
    }
    Ok(out)
}

/// The source region `[x0, x1) × [y0, y1)`, fractional.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Region {
    pub(crate) x0: f64,
    pub(crate) x1: f64,
    pub(crate) y0: f64,
    pub(crate) y1: f64,
}

/// A buffer of `width` × `height` pixels.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) width: usize,
    pub(crate) height: usize,
}

/// Pillow's two-pass LANCZOS of `region` of `source` to `width` × `height`.
/// Always returns a new buffer.
#[expect(
    clippy::float_cmp,
    reason = "the edges are float32 values, compared with whole numbers as Pillow does"
)]
pub(crate) fn lanczos(
    source: Source<'_>,
    region: Region,
    width: usize,
    height: usize,
) -> Result<Vec<u8>, TooLarge> {
    let x0 = fround(region.x0);
    let y0 = fround(region.y0);
    let x1 = fround(region.x1);
    let y1 = fround(region.y1);
    let need_horizontal = width != source.width || x0 != 0.0 || x1 != crate::num::float(width);
    let need_vertical = height != source.height || y0 != 0.0 || y1 != crate::num::float(height);
    // A pass whose axis is untouched is the identity, so its table is never built.
    let across = need_horizontal
        .then(|| coefficients(source.width, x0, x1, width))
        .transpose()?;
    let down = need_vertical
        .then(|| coefficients(source.height, y0, y1, height))
        .transpose()?;

    match (across, down) {
        (None, None) => copied(source.data),
        (None, Some(down)) => vertical(source.data, source.width, 0, &down),
        // The vertical pass would read every row, from the first.
        (Some(across), None) => {
            horizontal(source.data, source.width, 0, source.height, width, &across)
        }
        (Some(across), Some(down)) => both(source, width, &across, &down),
    }
}

/// Both passes, in Pillow's order (it changes the bytes, via the 8-bit
/// intermediate): the vertical pass goes first only when it removes over twice
/// as many rows as the horizontal pass removes columns.
fn both(
    source: Source<'_>,
    width: usize,
    across: &Coefficients,
    down: &Coefficients,
) -> Result<Vec<u8>, TooLarge> {
    let height = down.spans.len();
    let rows_removed = signed(source.height) - signed(height);
    let columns_removed = signed(source.width) - signed(width);
    if rows_removed > 0 && rows_removed > columns_removed * 2 {
        let columns = vertical(source.data, source.width, 0, down)?;
        return horizontal(&columns, source.width, 0, height, width, across);
    }
    // Only the rows the vertical pass will read.
    let (Some(first), Some(last)) = (down.spans.first(), down.spans.last()) else {
        return Ok(Vec::new());
    };
    let first_row = first.first;
    let row_count = unsigned(signed(last.first + last.count) - signed(first_row));
    let rows = horizontal(
        source.data,
        source.width,
        first_row,
        row_count,
        width,
        across,
    )?;
    vertical(&rows, width, first_row, down)
}
