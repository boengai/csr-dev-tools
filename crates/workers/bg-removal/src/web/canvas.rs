//! An `OffscreenCanvas` and its context, made as transformers.js makes them: no
//! context options.

use logic_bg_removal::Size;
use wasm_bindgen::{Clamped, JsCast, JsError};
use web_sys::{ImageData, OffscreenCanvas, OffscreenCanvasRenderingContext2d as Context};

use super::thrown;

pub(super) struct Canvas {
    element: OffscreenCanvas,
    context: Context,
    pub(super) size: Size,
}

impl Canvas {
    pub(super) fn new(size: Size) -> Result<Self, JsError> {
        let canvas = OffscreenCanvas::new(size.width, size.height).map_err(|e| thrown(&e))?;
        let context = canvas
            .get_context("2d")
            .map_err(|e| thrown(&e))?
            .and_then(|context| context.dyn_into::<Context>().ok())
            .ok_or_else(|| JsError::new("Failed to create canvas context"))?;
        Ok(Self {
            element: canvas,
            context,
            size,
        })
    }

    pub(super) fn draw_bitmap(&self, bitmap: &web_sys::ImageBitmap) -> Result<(), JsError> {
        self.context
            .draw_image_with_image_bitmap(bitmap, 0.0, 0.0)
            .map_err(|e| thrown(&e))
    }

    /// Draws `source` over the whole of this canvas, which resizes it.
    pub(super) fn draw_scaled(&self, source: &Self) -> Result<(), JsError> {
        self.context
            .draw_image_with_offscreen_canvas_and_dw_and_dh(
                &source.element,
                0.0,
                0.0,
                f64::from(self.size.width),
                f64::from(self.size.height),
            )
            .map_err(|e| thrown(&e))
    }

    /// The pixels of `rows` rows from `top`, as RGBA.
    pub(super) fn read(&self, top: u32, rows: u32) -> Result<Vec<u8>, JsError> {
        let data = self
            .context
            .get_image_data(
                0.0,
                f64::from(top),
                f64::from(self.size.width),
                f64::from(rows),
            )
            .map_err(|e| thrown(&e))?;
        Ok(data.data().0)
    }

    /// Writes `pixels`, full rows of RGBA, from row `top`.
    pub(super) fn write(&self, pixels: &[u8], top: u32) -> Result<(), JsError> {
        let data = ImageData::new_with_u8_clamped_array(Clamped(pixels), self.size.width)
            .map_err(|e| thrown(&e))?;
        self.context
            .put_image_data(&data, 0.0, f64::from(top))
            .map_err(|e| thrown(&e))
    }

    /// Lets the browser free the pixels now, not when it collects the canvas.
    pub(super) fn release(self) {
        self.element.set_width(0);
        self.element.set_height(0);
    }
}
