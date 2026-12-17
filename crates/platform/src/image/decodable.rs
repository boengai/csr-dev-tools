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
    use js_sys::{Array, Object, Promise};
    use wasm_bindgen::{JsCast, JsValue};

    use crate::{Error, reflect};

    /// The sides the image is decoded at: the data is read in full, whatever
    /// the size, and what is made of it is small.
    const SIDE: u32 = 16;
    const CALL: &str = "Window.createImageBitmap";

    /// `createImageBitmap` and `close` are called through `reflect`, not the
    /// typed `ImageBitmap` bindings, whose imports every page's main module
    /// would carry (about +160 B in main and +340 B in each page, measured) for a
    /// check only Image to PDF makes.
    pub(super) fn ask(
        bytes: &[u8],
        mime_type: &str,
    ) -> Result<impl Future<Output = Result<(), Error>> + use<>, Error> {
        let window: JsValue = crate::globals::window()?.into();
        let blob = crate::blob::from_bytes(bytes, mime_type)?;
        let options = Object::new();
        for key in ["resizeWidth", "resizeHeight"] {
            reflect::set(&options, key, &SIDE.into())?;
        }
        reflect::set(&options, "resizeQuality", &"low".into())?;
        // A page without the call (an old browser) has no answer to give.
        let promise = reflect::call_with(
            &window,
            "createImageBitmap",
            &Array::of2(&blob, &options),
            CALL,
        )?
        .unchecked_into::<Promise>();
        let settling = crate::promise::settle(&promise);
        Ok(async move {
            let bitmap = settling.await.map_err(Error::thrown(CALL))?;
            // Letting go of the pixels at once; a failure to is no answer.
            drop(reflect::call_with(
                &bitmap,
                "close",
                &Array::new(),
                "ImageBitmap.close",
            ));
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
