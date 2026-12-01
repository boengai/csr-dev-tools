//! The pixel types, shaped like `platform::image`'s so an Image Tool can bridge
//! them with `RgbaPixels::new(p.width(), p.height(), p.into_rgba())`, and the
//! rectangle, which has the same fields as `platform::image::Rect`.

use crate::num::{TooLarge, copied};

/// RGBA pixels, four bytes each, row by row from the top left, with straight
/// (non-premultiplied) alpha: what `getImageData` returns. React's `RgbaPixels`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaPixels {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
}

impl RgbaPixels {
    /// `None` unless `rgba` holds exactly `width * height * 4` bytes.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        let expected = u64::from(width)
            .checked_mul(u64::from(height))?
            .checked_mul(4)?;
        (u64::try_from(rgba.len()).ok()? == expected).then_some(Self {
            width,
            height,
            rgba,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    pub fn into_rgba(self) -> Vec<u8> {
        self.rgba
    }

    /// Pixels the crate made itself: `rgba` is exactly `width * height * 4` bytes,
    /// and both sizes came from `u32`-sized images.
    pub(crate) fn from_grid(width: usize, height: usize, rgba: Vec<u8>) -> Self {
        let size = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Self {
            width: size(width),
            height: size(height),
            rgba,
        }
    }

    /// A copy, or `TooLarge` where memory for it cannot be had.
    pub(crate) fn try_clone(&self) -> Result<Self, TooLarge> {
        Ok(Self {
            width: self.width,
            height: self.height,
            rgba: copied(&self.rgba)?,
        })
    }

    pub(crate) fn columns(&self) -> usize {
        self.width as usize
    }

    pub(crate) fn rows(&self) -> usize {
        self.height as usize
    }
}

/// `width * height * 4`, if a buffer that long can exist: Rust caps one at
/// `isize::MAX` bytes, which is 2 GiB on `wasm32`.
pub(crate) fn byte_len(width: u32, height: u32) -> Option<usize> {
    let bytes = u64::from(width)
        .checked_mul(u64::from(height))?
        .checked_mul(4)?;
    usize::try_from(bytes)
        .ok()
        .filter(|&len| isize::try_from(len).is_ok())
}

/// Pixels read once and prepared for any number of resamples: alpha is
/// premultiplied (Pillow's `RGBa`) unless every pixel is opaque. React's
/// `PreparedRgbaPixels`. Made by [`prepare`](crate::prepare).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedPixels {
    pub(crate) pixels: RgbaPixels,
    pub(crate) opaque: bool,
}

impl PreparedPixels {
    pub fn width(&self) -> u32 {
        self.pixels.width
    }

    pub fn height(&self) -> u32 {
        self.pixels.height
    }

    /// Every pixel had alpha 255, so the bytes are the source's own.
    pub fn is_opaque(&self) -> bool {
        self.opaque
    }

    /// The prepared bytes: premultiplied unless [`is_opaque`](Self::is_opaque).
    pub fn rgba(&self) -> &[u8] {
        &self.pixels.rgba
    }
}

/// An axis-aligned rectangle in pixels. Any field may be fractional, as for a
/// centred `cover` crop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A size in whole pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_buffer_is_four_bytes_a_pixel_if_it_can_exist() {
        assert_eq!(byte_len(3, 5), Some(60));
        assert_eq!(byte_len(0, 5), Some(0));
        // Four times u32::MAX is past `usize` on `wasm32`.
        assert_eq!(byte_len(u32::MAX, 1).is_some(), usize::BITS > 32);
        // 4 * u32::MAX^2 overflows even a u64.
        assert_eq!(byte_len(u32::MAX, u32::MAX), None);
        // Over what Rust lets one allocation hold, with no overflow.
        assert_eq!(byte_len(u32::MAX, 1 << 30), None);
    }
}
