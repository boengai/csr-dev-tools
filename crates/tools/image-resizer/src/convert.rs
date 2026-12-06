//! The resize: `main`'s `ImageResizer.process` and `processImage` for one image
//! under the mode, the sizes, the format and the quality, with the size of
//! canvas it will make bounded first.

use std::rc::Rc;

use logic_image_resize::{layout, quality_for, resolve_format};
use logic_resample::Rect;
use platform::image::{Canvas, Format};
use ui::shells::file_processor::{BatchOutput, Source};
use ui::shells::generator::Making;

use crate::Controls;
use crate::scaled::draw_scaled;
use crate::writable::writable;

/// Why there is no file, `main`'s messages for an image the browser could not
/// load or that has no size, and for a format it does not offer.
const LOAD_FAILED: &str = "Image loading failed: Failed to load image";
const NO_SIZE: &str = "Invalid image dimensions: image appears to be corrupted or empty";
const CANVAS_FAILED: &str = "Failed to convert canvas to blob";

pub(crate) fn resize(source: Rc<Source>, controls: Controls) -> Making<BatchOutput> {
    Box::pin(async move { make(&source, &controls).await })
}

/// The file `source` becomes under the controls.
async fn make(source: &Source, controls: &Controls) -> Result<BatchOutput, String> {
    let written = resolve_format(&controls.format, source.mime_type(), &writable().await);
    let kind = Format::from_mime_type(&written)
        .ok_or_else(|| format!("Invalid target format: {written}"))?;
    let image = source.image().ok_or(LOAD_FAILED)?;
    let (width, height) = (image.width(), image.height());
    if width == 0 || height == 0 {
        return Err(NO_SIZE.to_owned());
    }
    let made = layout(
        controls.mode,
        (width, height),
        controls.width,
        controls.height,
    )?;
    let (wide, high) = made.canvas;
    let canvas = Canvas::new(wide, high).map_err(|_| CANVAS_FAILED.to_owned())?;
    let area = Rect {
        x: 0.0,
        y: 0.0,
        width: f64::from(wide),
        height: f64::from(high),
    };
    if kind == Format::Jpeg {
        // A JPEG has no transparency: `main` fills it with white first.
        let white = platform::image::Rect {
            x: 0.0,
            y: 0.0,
            width: area.width,
            height: area.height,
        };
        canvas
            .set_fill_color("#ffffff")
            .and_then(|()| canvas.fill_rect(white))
            .map_err(|_| CANVAS_FAILED.to_owned())?;
    }
    draw_scaled(&canvas, image, made.source, area)?;
    let quality = quality_for(&written, &controls.quality);
    let encoded = canvas
        .encode(kind, Some(quality))
        .await
        .map_err(|_| CANVAS_FAILED.to_owned())?;
    if encoded.bytes.is_empty() {
        return Err(CANVAS_FAILED.to_owned());
    }
    Ok(BatchOutput {
        mime_type: encoded.mime_type,
        bytes: encoded.bytes,
        width: wide,
        height: high,
    })
}
