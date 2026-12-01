//! Pillow's `RGBA` ↔ `RGBa` conversions, in place: `isOpaque`, `premultiply` and
//! `unpremultiply` in `src/utils/resample.ts`.

use crate::num::clamp_u8;

pub(crate) fn is_opaque(rgba: &[u8]) -> bool {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .all(|pixel| pixel[3] == u8::MAX)
}

/// RGBA → `RGBa`: `c * a / 255`, rounded.
pub(crate) fn premultiply(rgba: &mut [u8]) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let alpha = u32::from(pixel[3]);
        for channel in &mut pixel[..3] {
            let t = u32::from(*channel) * alpha + 128;
            *channel = clamp_u8(i64::from(((t >> 8) + t) >> 8));
        }
    }
}

/// `RGBa` → RGBA: `c * 255 / a`, truncated and clamped. Alpha 0 and 255 are left as they are.
pub(crate) fn unpremultiply(rgba: &mut [u8]) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let alpha = i64::from(pixel[3]);
        if alpha == 0 || alpha == 255 {
            continue;
        }
        for channel in &mut pixel[..3] {
            *channel = clamp_u8(255 * i64::from(*channel) / alpha);
        }
    }
}
