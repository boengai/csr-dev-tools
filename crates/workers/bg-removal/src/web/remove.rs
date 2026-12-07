//! The steps of `main`'s pipeline (transformers.js 4.3.1, background-removal),
//! with `logic-bg-removal` doing the arithmetic.

use js_sys::{Array, Uint8Array};
use logic_bg_removal::{Size, model_input_size, pixels};
use wasm_bindgen::{JsCast, JsError, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, ImageBitmap, WorkerGlobalScope};

use super::canvas::Canvas;
use super::{memory_bytes, model, reply_for, thrown};
use crate::request::{REPLY_HEADER, reply_header};

/// The reply for the image file `image`: its pixels with the mask as alpha.
pub(super) async fn background(image: &[u8], mime_type: &str) -> Result<Uint8Array, JsError> {
    let decoded = decode(image, mime_type).await?;
    let image = decoded.size;
    let input = model_input_size(image).ok_or_else(|| JsError::new("The image has no pixels"))?;

    // `rgb()`: the image's colours, every pixel opaque.
    let colours = Canvas::new(image)?;
    for (top, rows) in image.strips() {
        let mut strip = decoded.read(top, rows)?;
        pixels::make_opaque(&mut strip);
        colours.write(&strip, top)?;
    }
    decoded.release();

    let small = resized(&colours, input)?;
    let tensor = pixels::tensor(&small, input)
        .ok_or_else(|| JsError::new("The canvas gave pixels of another size"))?;
    drop(small);
    let output = model::run(&tensor, input)?;
    drop(tensor);

    let mask = Canvas::new(input)?;
    mask.write(&pixels::grey_mask(&output), 0)?;
    // Resized back, unless the model saw the image at its own size.
    let full = if input == image {
        mask
    } else {
        let full = Canvas::new(image)?;
        full.draw_scaled(&mask)?;
        mask.release();
        full
    };
    // A canvas too large for the browser draws nothing and reads as zeroes,
    // which would be a fully transparent result. The mask's pixels are opaque,
    // so a clear one means nothing was drawn. Asked before the reply, four bytes
    // a pixel, is allocated.
    if full.read(0, 1)?.get(3) == Some(&0) {
        return Err(JsError::new("The image is too large for this browser"));
    }

    let reply = reply_for(image)?;
    let mut offset = u32::try_from(REPLY_HEADER).unwrap_or(u32::MAX);
    for (top, rows) in image.strips() {
        let mut strip = colours.read(top, rows)?;
        let mask = full.read(top, rows)?;
        pixels::put_alpha(&mut strip, &mask)
            .ok_or_else(|| JsError::new("The canvas gave pixels of another size"))?;
        let end = u32::try_from(strip.len())
            .ok()
            .and_then(|length| offset.checked_add(length))
            .ok_or_else(|| JsError::new("The image is too large"))?;
        reply.subarray(offset, end).copy_from(&strip);
        offset = end;
    }
    colours.release();
    full.release();
    // Last, so that it counts every allocation of this run.
    reply
        .subarray(0, u32::try_from(REPLY_HEADER).unwrap_or(u32::MAX))
        .copy_from(&reply_header(image.width, image.height, memory_bytes()));
    Ok(reply)
}

/// `source` resized to `size` on a canvas, and its pixels. At its own size it is
/// read as it is, as `RawImage.resize` returns the image itself.
fn resized(source: &Canvas, size: Size) -> Result<Vec<u8>, JsError> {
    if source.size == size {
        return source.read(0, size.height);
    }
    let target = Canvas::new(size)?;
    target.draw_scaled(source)?;
    let pixels = target.read(0, size.height)?;
    target.release();
    Ok(pixels)
}

/// `RawImage.fromBlob`: the file drawn on a canvas of its own size.
async fn decode(image: &[u8], mime_type: &str) -> Result<Canvas, JsError> {
    let parts = Array::of1(&Uint8Array::from(image));
    let options = BlobPropertyBag::new();
    options.set_type(mime_type);
    let blob =
        Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(|e| thrown(&e))?;
    let scope: WorkerGlobalScope = js_sys::global().unchecked_into();
    let decoding = scope
        .create_image_bitmap_with_blob(&blob)
        .map_err(|e| thrown(&e))?;
    let bitmap: ImageBitmap = JsFuture::from(decoding)
        .await
        .map_err(|e: JsValue| thrown(&e))?
        .unchecked_into();
    let canvas = Canvas::new(Size {
        width: bitmap.width(),
        height: bitmap.height(),
    })?;
    canvas.draw_bitmap(&bitmap)?;
    bitmap.close();
    Ok(canvas)
}
