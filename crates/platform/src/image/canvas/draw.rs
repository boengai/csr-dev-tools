//! Drawing on a canvas, and reading and writing its pixels.

use super::Canvas;
use crate::Error;
use crate::image::{Image, Pixels, Rect};

/// Drawing: `fillStyle`, `fillRect`, `clearRect` and `drawImage`.
impl Canvas {
    /// Sets `fillStyle` to a CSS colour, as for `fillRect` and `fillText`.
    pub fn set_fill_color(&self, css_color: &str) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context.set_fill_style_str(css_color);
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = css_color;
            Err(Error::Unsupported)
        }
    }

    pub fn fill_rect(&self, rect: Rect) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context
                .fill_rect(rect.x, rect.y, rect.width, rect.height);
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = rect;
            Err(Error::Unsupported)
        }
    }

    pub fn clear_rect(&self, rect: Rect) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context
                .clear_rect(rect.x, rect.y, rect.width, rect.height);
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = rect;
            Err(Error::Unsupported)
        }
    }

    /// `drawImage(image, x, y, width, height)`: the whole image, scaled into
    /// `to`. `main` draws a whole image this way, and never with the 2
    /// argument form, so an SVG that has only a `viewBox` is not mis-mapped.
    pub fn draw_image(&self, image: &Image, to: Rect) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context
                .draw_image_with_html_image_element_and_dw_and_dh(
                    image.element(),
                    to.x,
                    to.y,
                    to.width,
                    to.height,
                )
                .map_err(Error::thrown("CanvasRenderingContext2D.drawImage"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (image, to);
            Err(Error::Unsupported)
        }
    }

    /// `drawImage` with a source rectangle: the part of the image in `from`,
    /// scaled into `to`. A `from` that overhangs the image is clipped by the
    /// browser, with `to` clipped in proportion.
    ///
    /// Firefox draws nothing for an SVG that has a `viewBox` and no size of
    /// its own, and reports no error. `main` has the same limit in its
    /// crops and no screen reaches it, as `canvas.ts` records.
    pub fn draw_image_region(&self, image: &Image, from: Rect, to: Rect) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context
                .draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                    image.element(),
                    from.x,
                    from.y,
                    from.width,
                    from.height,
                    to.x,
                    to.y,
                    to.width,
                    to.height,
                )
                .map_err(Error::thrown("CanvasRenderingContext2D.drawImage"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (image, from, to);
            Err(Error::Unsupported)
        }
    }

    /// `drawImage(canvas, x, y)`: another canvas, at its own size.
    pub fn draw_canvas(&self, source: &Canvas, x: f64, y: f64) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            self.context
                .draw_image_with_html_canvas_element(source.element(), x, y)
                .map_err(Error::thrown("CanvasRenderingContext2D.drawImage"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (source, x, y);
            Err(Error::Unsupported)
        }
    }
}

/// Pixels: `getImageData` and `putImageData`.
impl Canvas {
    /// The part of `image` at `x`, `y` of its own pixels, `width` by `height`,
    /// read through this canvas as `main`'s `readImagePixels` reads a tile: the
    /// canvas is cleared, the whole image is drawn at its own size and offset so
    /// that the tile lands at the canvas's top left, and that corner is read.
    /// The whole image is always drawn with the 5-argument `drawImage`
    /// ([`Canvas::draw_image`]), since the 9-argument form mis-maps an SVG
    /// that has only a `viewBox`. The canvas must be at least `width` by
    /// `height`, and is best made with [`Canvas::new_readable`].
    pub fn read_image_tile(
        &self,
        image: &Image,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Result<Pixels, Error> {
        self.clear_rect(Rect {
            x: 0.0,
            y: 0.0,
            width: f64::from(width),
            height: f64::from(height),
        })?;
        self.draw_image(
            image,
            Rect {
                x: -f64::from(x),
                y: -f64::from(y),
                width: f64::from(image.width()),
                height: f64::from(image.height()),
            },
        )?;
        self.read_pixels(0, 0, width, height)
    }

    /// The pixels drawn unscaled with their top left at `x`, `y`, over what the
    /// canvas holds: `putImageData` replaces what it covers, alpha and all,
    /// so they are put on a canvas of their own and that is drawn here.
    pub fn draw_pixels(&self, pixels: &Pixels, x: f64, y: f64) -> Result<(), Error> {
        let holder = Self::new(pixels.width(), pixels.height())?;
        holder.write_pixels(pixels, 0, 0)?;
        self.draw_canvas(&holder, x, y)
    }

    /// `getImageData`: the pixels of the `width` by `height` region whose top
    /// left is at `x`, `y`. A region outside the canvas reads as transparent
    /// black, and an empty one, or a canvas that taints, is [`Error::Browser`].
    pub fn read_pixels(&self, x: i32, y: i32, width: u32, height: u32) -> Result<Pixels, Error> {
        #[cfg(target_arch = "wasm32")]
        {
            let data = self
                .context
                .get_image_data(
                    f64::from(x),
                    f64::from(y),
                    f64::from(width),
                    f64::from(height),
                )
                .map_err(Error::thrown("CanvasRenderingContext2D.getImageData"))?;
            Pixels::new(data.width(), data.height(), data.data().0).ok_or(Error::Browser {
                call: "CanvasRenderingContext2D.getImageData",
                message: "the pixels are not four bytes each".into(),
            })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (x, y, width, height);
            Err(Error::Unsupported)
        }
    }

    /// `putImageData`: the pixels, with their top left at `x`, `y`. They
    /// replace what is there, alpha and all, instead of drawing over it.
    pub fn write_pixels(&self, pixels: &Pixels, x: i32, y: i32) -> Result<(), Error> {
        #[cfg(target_arch = "wasm32")]
        {
            let data = web_sys::ImageData::new_with_u8_clamped_array_and_sh(
                wasm_bindgen::Clamped(pixels.rgba()),
                pixels.width(),
                pixels.height(),
            )
            .map_err(Error::thrown("ImageData"))?;
            self.context
                .put_image_data(&data, f64::from(x), f64::from(y))
                .map_err(Error::thrown("CanvasRenderingContext2D.putImageData"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (pixels, x, y);
            Err(Error::Unsupported)
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    const RECT: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 4.0,
        height: 4.0,
    };

    #[test]
    fn every_drawing_call_is_unsupported_on_the_host() {
        let canvas = Canvas::host(4, 4);
        let image = Image::host(4, 4);
        let pixels = Pixels::new(1, 1, vec![0; 4]).unwrap();
        let unsupported = Err(Error::Unsupported);
        assert_eq!(canvas.set_fill_color("red"), unsupported);
        assert_eq!(canvas.fill_rect(RECT), unsupported);
        assert_eq!(canvas.clear_rect(RECT), unsupported);
        assert_eq!(canvas.draw_image(&image, RECT), unsupported);
        assert_eq!(canvas.draw_image_region(&image, RECT, RECT), unsupported);
        assert_eq!(canvas.draw_canvas(&canvas, 0.0, 0.0), unsupported);
        assert_eq!(canvas.read_pixels(0, 0, 1, 1), Err(Error::Unsupported));
        assert_eq!(canvas.write_pixels(&pixels, 0, 0), unsupported);
        assert_eq!(canvas.draw_pixels(&pixels, 0.0, 0.0), unsupported);
        assert_eq!(
            canvas.read_image_tile(&image, 0, 0, 1, 1),
            Err(Error::Unsupported)
        );
    }
}
