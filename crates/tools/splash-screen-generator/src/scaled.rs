//! `createScaledDrawer` of `main`'s `src/utils/canvas.ts`, for a whole image,
//! over the browser: `logic-resample`'s `WholeDrawer` says what each draw asks
//! of the canvas, and `platform::image` makes the calls. The image is read once,
//! on the first reduction, in tiles of at most 4096 square (iOS Safari refuses a
//! larger canvas), and kept with its reductions for the next asset; the scratch canvas it
//! was read through is freed after that draw.

use logic_resample::{Rect, Size, Tile, WholeDraw, WholeDrawer};
use platform::image::{Canvas, Image, Pixels};

/// One image drawn into many assets.
pub(crate) struct ScaledDrawer<'a> {
    image: &'a Image,
    whole: WholeDrawer,
    /// The canvas the image's tiles are read through, made for the first.
    scratch: Option<Canvas>,
}

impl<'a> ScaledDrawer<'a> {
    pub(crate) fn new(image: &'a Image, reducing_gap: f64) -> Self {
        let natural = Size {
            width: image.width(),
            height: image.height(),
        };
        Self {
            image,
            whole: WholeDrawer::new(natural, reducing_gap),
            scratch: None,
        }
    }

    /// `drawImage(image, 0, 0, w, h, x, y, width, height)` for the whole image.
    pub(crate) fn draw(&mut self, canvas: &Canvas, target: Rect) -> Result<(), String> {
        let (image, scratch) = (self.image, &mut self.scratch);
        let read = |tile: Tile| read_tile(image, scratch, tile);
        let drawn = self.whole.draw(target, read);
        // Only the first draw reads: the pixels are kept, so the canvas (up to
        // 64 MiB for a 4096-square tile) is freed rather than held for the run.
        self.scratch = None;
        match drawn.map_err(|e| e.to_string())? {
            WholeDraw::Image => canvas.draw_image(image, to_platform(target)),
            WholeDraw::Pixels { pixels, x, y } => {
                let (width, height) = (pixels.width(), pixels.height());
                let pixels = Pixels::new(width, height, pixels.into_rgba())
                    .ok_or("The resampled pixels are not four bytes each")?;
                canvas.draw_pixels(&pixels, x, y)
            }
        }
        .map_err(|error| error.to_string())
    }
}

/// One tile of the image at its own size. The first tile is the largest, so
/// the scratch canvas made for it holds any.
fn read_tile(image: &Image, scratch: &mut Option<Canvas>, tile: Tile) -> Result<Vec<u8>, String> {
    let canvas = match scratch {
        Some(canvas) => canvas,
        empty => empty.insert(
            Canvas::new_readable(tile.width, tile.height).map_err(|error| error.to_string())?,
        ),
    };
    canvas
        .read_image_tile(image, tile.x, tile.y, tile.width, tile.height)
        .map(Pixels::into_rgba)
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
