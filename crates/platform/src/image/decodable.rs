//! Whether the browser can decode an image's data, as `main`'s Image to PDF
//! asks it of a JPEG before the file goes in a PDF (#880).
//!
//! An `<img>` loads a file whose header is good and whose data is cut off, and
//! draws part of it. `createImageBitmap` refuses it, which is what a PDF needs:
//! a page with nothing to show is worse than a file left out.

use crate::Error;

/// Decodes `bytes`, an image file of `mime_type`, at 16 × 16 pixels and lets go
/// of the result at once, so no bitmap stays alive. `Ok` when the browser
/// decoded it, [`Error::Browser`] when it refused, and [`Error::Unsupported`]
/// where there is no browser to ask: the host, or a page with no
/// `createImageBitmap`.
pub fn decodes(bytes: &[u8], mime_type: &str) -> impl Future<Output = Result<(), Error>> + use<> {
    #[cfg(target_arch = "wasm32")]
    {
        let asking = web::ask(bytes, mime_type);
        async move { asking?.await }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (bytes, mime_type);
        std::future::ready(Err(Error::Unsupported))
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsCast;
    use web_sys::{ImageBitmap, ImageBitmapOptions, ResizeQuality};

    use crate::Error;

    /// The sides the image is decoded at: the data is read in full, whatever
    /// the size, and what is made of it is small.
    const SIDE: u32 = 16;

    pub(super) fn ask(
        bytes: &[u8],
        mime_type: &str,
    ) -> Result<impl Future<Output = Result<(), Error>> + use<>, Error> {
        let window = crate::globals::window()?;
        // A page without the call (an old browser) has no answer to give.
        if !js_sys::Reflect::has(&window, &"createImageBitmap".into()).unwrap_or(false) {
            return Err(Error::Unsupported);
        }
        let blob = crate::blob::from_bytes(bytes, mime_type)?;
        let options = ImageBitmapOptions::new();
        options.set_resize_width(SIDE);
        options.set_resize_height(SIDE);
        options.set_resize_quality(ResizeQuality::Low);
        let promise = window
            .create_image_bitmap_with_blob_and_image_bitmap_options(&blob, &options)
            .map_err(Error::thrown("Window.createImageBitmap"))?;
        let settling = crate::promise::settle(&promise);
        Ok(async move {
            let value = settling
                .await
                .map_err(Error::thrown("Window.createImageBitmap"))?;
            if let Ok(bitmap) = value.dyn_into::<ImageBitmap>() {
                bitmap.close();
            }
            Ok(())
        })
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    #[test]
    fn there_is_no_browser_to_ask_on_the_host() {
        let mut asking = pin!(decodes(b"not an image", "image/jpeg"));
        let mut context = Context::from_waker(Waker::noop());
        assert_eq!(
            asking.as_mut().poll(&mut context),
            Poll::Ready(Err(Error::Unsupported))
        );
    }
}
