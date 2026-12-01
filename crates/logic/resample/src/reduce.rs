//! Pillow's integer box pre-reduction: `reduceMultiplier` and `reduceBlocks` in
//! `src/utils/resample.ts` (libImaging/Reduce.c).

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use crate::num::{TooLarge, filled, float, fround, product, signed, trunc, unsigned};
use crate::pixels::RgbaPixels;

/// A box of whole pixels, `[x0, x1) × [y0, y1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Bounds {
    pub(crate) x0: usize,
    pub(crate) x1: usize,
    pub(crate) y0: usize,
    pub(crate) y1: usize,
}

/// Pillow's `division_UINT32(count, 8)`: 2^32 / (256 · count) in float32, truncated.
/// A block of over 2^24 pixels truncates to 0, so it averages to transparent black, as in React.
fn multiplier(count: usize) -> u64 {
    u64::try_from(trunc(fround(4_294_967_296.0 / (256.0 * float(count))))).unwrap_or(0)
}

/// `Math.floor((hi - lo - 1) / scale) + 1`: the blocks along `[lo, hi)`, none for an empty span.
fn blocks(lo: usize, hi: usize, scale: usize) -> usize {
    unsigned((signed(hi) - signed(lo) - 1).div_euclid(signed(scale)) + 1)
}

/// The rounded average of each `x_scale` × `y_scale` block of `bounds` in
/// `pixels` (`pixels_width` wide); blocks cut off by the right or bottom edge
/// average only the pixels they hold.
pub(crate) fn reduce_blocks(
    pixels: &[u8],
    pixels_width: usize,
    bounds: Bounds,
    x_scale: usize,
    y_scale: usize,
) -> Result<RgbaPixels, TooLarge> {
    let width = blocks(bounds.x0, bounds.x1, x_scale);
    let height = blocks(bounds.y0, bounds.y1, y_scale);
    let mut out = filled(product(&[width, height, 4])?, 0_u8)?;
    let full_multiplier = multiplier(x_scale * y_scale);

    for y in 0..height {
        let top = bounds.y0 + y * y_scale;
        let rows = y_scale.min(bounds.y1 - top);
        for x in 0..width {
            let left = bounds.x0 + x * x_scale;
            let columns = x_scale.min(bounds.x1 - left);
            let count = rows * columns;
            let mut sums = [u64::try_from(count >> 1).unwrap_or(0); 4];
            for yy in top..top + rows {
                let start = (yy * pixels_width + left) * 4;
                for pixel in pixels[start..start + columns * 4].as_chunks::<4>().0 {
                    for (sum, &byte) in sums.iter_mut().zip(pixel) {
                        *sum += u64::from(byte);
                    }
                }
            }
            let multiplier = if count == x_scale * y_scale {
                full_multiplier
            } else {
                multiplier(count)
            };
            let o = (y * width + x) * 4;
            for (slot, sum) in out[o..o + 4].iter_mut().zip(sums) {
                // `sum * multiplier / 2^24`, floored.
                *slot = u8::try_from((sum * multiplier) >> 24).unwrap_or(u8::MAX);
            }
        }
    }

    Ok(RgbaPixels::from_grid(width, height, out))
}

/// Which reduction: the factors and the box they cover. A caller-owned memo
/// of reductions, [`ReduceCache`], is keyed by this.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ReduceKey {
    pub(crate) x_scale: usize,
    pub(crate) y_scale: usize,
    pub(crate) bounds: Bounds,
}

/// A memo of `reduce()` results, keyed by factors and box. Share one across
/// the resamples of the same prepared source (one source, many icon sizes);
/// it does not know which source it holds.
#[derive(Debug, Default)]
pub struct ReduceCache {
    entries: HashMap<ReduceKey, RgbaPixels>,
}

impl ReduceCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many reductions are held.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn get_or_reduce(
        &mut self,
        key: ReduceKey,
        reduce: impl FnOnce() -> Result<RgbaPixels, TooLarge>,
    ) -> Result<&RgbaPixels, TooLarge> {
        match self.entries.entry(key) {
            Entry::Occupied(held) => Ok(held.into_mut()),
            Entry::Vacant(room) => Ok(room.insert(reduce()?)),
        }
    }
}

/// `Math.trunc(n) || 1` for a block factor: a factor of 0 reduces nothing, as 1.
pub(crate) fn factor(ratio: f64) -> usize {
    unsigned(trunc(ratio)).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_multiplier_of_a_block_over_2_pow_24_pixels_is_zero_as_in_react() {
        assert_eq!(multiplier(1), 16_777_216);
        assert_eq!(multiplier(1 << 24), 1);
        assert_eq!(multiplier((1 << 24) + 1), 0);
    }
}
