//! Canvas and the browser's image codecs (ADR-0033 §1, "Platform APIs").
//!
//! Decoding, `drawImage`, `getImageData` and `putImageData`, `fillText`, and
//! `toBlob` are calls to the browser, so the output files are the browser's
//! own, byte for byte, and the JPEG quality scale is the one `main` shows.
//! Pixel arithmetic is not here: resampling is `logic(resample)`, which reads
//! and writes a [`Pixels`].
//!
//! The flow is bytes in, bytes out, so no file or blob type crosses the API:
//! [`decode`] takes the bytes of an image and gives an [`Image`], a [`Canvas`]
//! draws it, and [`Canvas::encode`] gives the bytes of a file. Turning bytes
//! into a data URI or an object URL is not this module's job. [`decodes`] asks
//! the browser whether an image's data decodes at all.

mod canvas;
mod decodable;
mod decode;
mod encode;

pub use canvas::{Canvas, TextAlign, TextBaseline};
pub use decodable::decodes;
pub use decode::{Image, decode};
pub use encode::{Encoded, Format, writable_formats};

/// A rectangle in canvas pixels. The browser takes fractions, so these are
/// not rounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// RGBA pixels, four bytes each, row by row from the top left: what
/// `getImageData` returns and `putImageData` takes. The colours are not
/// premultiplied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Pixels {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_hold_exactly_four_bytes_per_pixel() {
        let pixels = Pixels::new(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        assert_eq!((pixels.width(), pixels.height()), (2, 1));
        assert_eq!(pixels.rgba(), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(pixels.into_rgba(), [1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn pixels_of_the_wrong_length_are_refused() {
        assert_eq!(Pixels::new(2, 1, vec![0; 7]), None);
        assert_eq!(Pixels::new(2, 1, vec![0; 9]), None);
        assert_eq!(Pixels::new(0, 5, Vec::new()).unwrap().rgba(), &[] as &[u8]);
    }

    #[test]
    fn pixels_whose_size_overflows_are_refused() {
        assert_eq!(Pixels::new(u32::MAX, u32::MAX, Vec::new()), None);
    }
}
