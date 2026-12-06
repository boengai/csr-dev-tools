//! `createScaledDrawer` of `src/utils/canvas.ts` for a whole image, without the
//! canvas: one image drawn into many rectangles, as the Favicon and Splash
//! Screen Generators do. [`WholeDrawer::draw`] decides what each draw asks of
//! the canvas ([`WholeDraw`]); the canvas calls stay with `platform::image`.
//!
//! The image is read once, on the first draw that reduces it, and kept with
//! its reductions for the next one, so the sizes of a batch share the work.

use std::fmt;

use crate::pixels::{PreparedPixels, Rect, RgbaPixels, Size};
use crate::plan::{ScaledDrawPlan, Tile, plan_scaled_draw};
use crate::read::{ReadError, read_image_pixels};
use crate::reduce::ReduceCache;
use crate::resample::{ResampleError, ResampleOptions, resample_prepared};

/// What the canvas does to draw the whole image into a rectangle.
#[derive(Clone, Debug, PartialEq)]
pub enum WholeDraw {
    /// Draw the image into the rectangle with the browser's `drawImage`, in its
    /// 5-argument form: the 9-argument one mis-maps an SVG that has only a
    /// `viewBox`.
    Image,
    /// Paint these pixels unscaled, their top left at `x`, `y`, over what the
    /// canvas holds.
    Pixels { pixels: RgbaPixels, x: f64, y: f64 },
}

/// Why an image could not be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawError<E> {
    /// The image could not be read.
    Read(ReadError<E>),
    /// The reduction was refused.
    Resample(ResampleError),
}

impl<E: fmt::Display> fmt::Display for DrawError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => error.fmt(f),
            Self::Resample(error) => error.fmt(f),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for DrawError<E> {}

/// One image of `natural` pixels drawn into many rectangles.
#[derive(Debug)]
pub struct WholeDrawer {
    natural: Size,
    reducing_gap: f64,
    pixels: Option<PreparedPixels>,
    reduced: ReduceCache,
    /// The last reduction, which a draw of the same size is given again: a
    /// splash screen of a square image is the same size in both orientations.
    last: Option<RgbaPixels>,
}

impl WholeDrawer {
    /// `reducing_gap` is Pillow's, `main`'s `THUMBNAIL_REDUCING_GAP` (2) for the
    /// generators.
    pub fn new(natural: Size, reducing_gap: f64) -> Self {
        Self {
            natural,
            reducing_gap,
            pixels: None,
            reduced: ReduceCache::new(),
            last: None,
        }
    }

    /// What drawing the whole image into `target` asks of the canvas. A draw
    /// that reduces is resampled here, from the image's pixels, which
    /// `read_tile` gives (see [`read_image_pixels`]) the first time one is
    /// needed and never again; any other is left to the browser.
    pub fn draw<E>(
        &mut self,
        target: Rect,
        read_tile: impl FnMut(Tile) -> Result<Vec<u8>, E>,
    ) -> Result<WholeDraw, DrawError<E>> {
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            width: f64::from(self.natural.width),
            height: f64::from(self.natural.height),
        };
        let ScaledDrawPlan::Resample { position, size } =
            plan_scaled_draw(whole, target, self.natural)
        else {
            return Ok(WholeDraw::Image);
        };
        let (x, y) = (position.x, position.y);
        if let Some(last) = &self.last
            && (last.width(), last.height()) == (size.width, size.height)
        {
            let pixels = last.clone();
            return Ok(WholeDraw::Pixels { pixels, x, y });
        }
        let pixels = match &mut self.pixels {
            Some(pixels) => pixels,
            unread => {
                unread.insert(read_image_pixels(self.natural, read_tile).map_err(DrawError::Read)?)
            }
        };
        let options = ResampleOptions {
            reducing_gap: Some(self.reducing_gap),
            reduce_cache: Some(&mut self.reduced),
        };
        let pixels = resample_prepared(pixels, whole, size.width, size.height, options)
            .map_err(DrawError::Resample)?;
        self.last = Some(pixels.clone());
        Ok(WholeDraw::Pixels { pixels, x, y })
    }
}
