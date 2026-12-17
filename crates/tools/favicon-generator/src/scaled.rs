//! `createScaledDrawer` of `main`'s `src/utils/canvas.ts`, for a whole image: a
//! draw that reduces is resampled on the CPU with Lanczos (`logic-resample`) and
//! painted 1:1, so it composites over what the canvas holds; one that does not
//! is left to the browser's `drawImage`. The decisions and the arithmetic are
//! `logic-resample`'s; the canvas calls are `platform::image`'s.
//!
//! The image is read once, on the first reduction, in tiles of at most 4096
//! square (iOS Safari refuses a larger canvas), and kept with its reductions
//! for the next size.

use logic_resample::{
    PreparedPixels, ReadError, Rect, ReduceCache, ResampleOptions, RgbaPixels, ScaledDrawPlan,
    Size, Tile, plan_read_tiles, plan_scaled_draw, read_image_pixels, resample_prepared,
};
use platform::image::{Canvas, Image, Pixels};

/// One image drawn to many sizes.
pub(crate) struct ScaledDrawer<'a> {
    image: &'a Image,
    natural: Size,
    gap: f64,
    pixels: Option<PreparedPixels>,
    reduced: ReduceCache,
}

impl<'a> ScaledDrawer<'a> {
    pub(crate) fn new(image: &'a Image, gap: f64) -> Self {
        Self {
            image,
            natural: Size {
                width: image.width(),
                height: image.height(),
            },
            gap,
            pixels: None,
            reduced: ReduceCache::new(),
        }
    }

    /// `drawImage(image, 0, 0, w, h, x, y, width, height)` for the whole image.
    pub(crate) fn draw_whole(&mut self, canvas: &Canvas, target: Rect) -> Result<(), String> {
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            width: f64::from(self.natural.width),
            height: f64::from(self.natural.height),
        };
        match plan_scaled_draw(whole, target, self.natural) {
            // A whole image is drawn with the 5-argument form: the 9-argument one
            // mis-maps an SVG that has only a `viewBox`.
            ScaledDrawPlan::DrawImage => canvas
                .draw_image(self.image, to_platform(target))
                .map_err(|error| error.to_string()),
            ScaledDrawPlan::Resample { position, size } => {
                if self.pixels.is_none() {
                    self.pixels = Some(self.read()?);
                }
                let Some(pixels) = &self.pixels else {
                    return Err(UNREAD.to_owned());
                };
                let resampled = resample_prepared(
                    pixels,
                    whole,
                    size.width,
                    size.height,
                    ResampleOptions {
                        reducing_gap: Some(self.gap),
                        reduce_cache: Some(&mut self.reduced),
                    },
                )
                .map_err(|error| error.to_string())?;
                paint(canvas, resampled, position.x, position.y)
            }
        }
    }

    /// The whole image at full size, tile by tile: each tile draws the image
    /// 1:1, offset so that the tile lands on a scratch canvas.
    fn read(&self) -> Result<PreparedPixels, String> {
        // The first tile is the largest, so the scratch canvas holds any.
        let first = plan_read_tiles(self.natural)
            .into_iter()
            .next()
            .ok_or(UNREAD)?;
        let scratch =
            Canvas::new_readable(first.width, first.height).map_err(|error| error.to_string())?;
        let read = |tile: Tile| -> Result<Vec<u8>, String> {
            let everything = platform::image::Rect {
                x: -f64::from(tile.x),
                y: -f64::from(tile.y),
                width: f64::from(self.natural.width),
                height: f64::from(self.natural.height),
            };
            scratch
                .clear_rect(platform::image::Rect {
                    x: 0.0,
                    y: 0.0,
                    width: f64::from(tile.width),
                    height: f64::from(tile.height),
                })
                .and_then(|()| scratch.draw_image(self.image, everything))
                .and_then(|()| scratch.read_pixels(0, 0, tile.width, tile.height))
                .map(Pixels::into_rgba)
                .map_err(|error| error.to_string())
        };
        read_image_pixels(self.natural, read).map_err(|error: ReadError<String>| error.to_string())
    }
}

const UNREAD: &str = "Cannot read an empty image";

/// The resampled pixels, on a canvas of their own size, drawn unscaled at
/// `(x, y)` over what `canvas` holds.
fn paint(canvas: &Canvas, resampled: RgbaPixels, x: f64, y: f64) -> Result<(), String> {
    let (width, height) = (resampled.width(), resampled.height());
    let pixels = Pixels::new(width, height, resampled.into_rgba())
        .ok_or_else(|| "The resampled pixels are not four bytes each".to_owned())?;
    let writer = Canvas::new(width, height).map_err(|error| error.to_string())?;
    writer
        .write_pixels(&pixels, 0, 0)
        .and_then(|()| canvas.draw_canvas(&writer, x, y))
        .map_err(|error| error.to_string())
}

fn to_platform(rect: Rect) -> platform::image::Rect {
    platform::image::Rect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: rect.height,
    }
}
