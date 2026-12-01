//! Decoding an image from its bytes, as `main`'s `loadImageFromBlob` does:
//! an `<img>` loads an object URL of the bytes, so SVG decodes too, which
//! `createImageBitmap` would refuse.

use crate::Error;

/// A decoded image, ready for [`Canvas::draw_image`](super::Canvas::draw_image).
/// Opaque: it holds the browser's `<img>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    width: u32,
    height: u32,
    #[cfg(target_arch = "wasm32")]
    element: web_sys::HtmlImageElement,
}

impl Image {
    /// The image's own width in pixels (`naturalWidth`). An SVG with no size
    /// of its own may have none, and then this is 0.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The image's own height in pixels (`naturalHeight`).
    pub fn height(&self) -> u32 {
        self.height
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn element(&self) -> &web_sys::HtmlImageElement {
        &self.element
    }

    /// Only the host tests can make one, to prove each call taking an image
    /// returns `Unsupported`.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(super) fn host(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

/// Decodes `bytes`, an image file of `mime_type` (`image/svg+xml` for an
/// SVG). An image the browser cannot read is [`Error::Browser`], as `main`
/// rejects it, and the bytes of a file that is not an image are one too.
pub fn decode(bytes: &[u8], mime_type: &str) -> impl Future<Output = Result<Image, Error>> + use<> {
    #[cfg(target_arch = "wasm32")]
    {
        // Loading now, so the object URL is revoked even if the future is dropped unpolled.
        let loading = web::load(bytes, mime_type);
        async move { loading?.await }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (bytes, mime_type);
        std::future::ready(Err(Error::Unsupported))
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use js_sys::{Array, Promise, Uint8Array};
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{Blob, BlobPropertyBag, HtmlImageElement, Url};

    use super::Image;
    use crate::Error;

    pub(super) fn load(
        bytes: &[u8],
        mime_type: &str,
    ) -> Result<impl Future<Output = Result<Image, Error>> + use<>, Error> {
        let document = crate::globals::document()?;
        let parts = Array::of1(&Uint8Array::from(bytes));
        let options = BlobPropertyBag::new();
        options.set_type(mime_type);
        let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)
            .map_err(Error::thrown("Blob"))?;
        let element: HtmlImageElement = document
            .create_element("img")
            .map_err(Error::thrown("Document.createElement"))?
            .dyn_into()
            .map_err(|_| Error::WrongElement {
                expected: "an <img>",
            })?;
        element.set_cross_origin(Some("anonymous"));
        let url = Url::create_object_url_with_blob(&blob)
            .map_err(Error::thrown("URL.createObjectURL"))?;
        // The URL is revoked when the image has loaded or failed, whether or
        // not anyone still waits for it: the handler does it, not the future.
        // `load` resolves the promise and `error` rejects it. Only one of
        // them fires, and it frees the handler.
        let loaded = Promise::new(&mut |resolve, reject| {
            let url = url.clone();
            let handler = Closure::once_into_js(move |event: web_sys::Event| {
                // There is nothing to do about a URL that will not revoke.
                drop(Url::revoke_object_url(&url));
                let settle = if event.type_() == "load" {
                    resolve
                } else {
                    reject
                };
                drop(settle.call1(&JsValue::NULL, &event));
            });
            element.set_onload(Some(handler.unchecked_ref()));
            element.set_onerror(Some(handler.unchecked_ref()));
        });
        let settling = crate::promise::settle(&loaded);
        element.set_src(&url);

        Ok(async move {
            let settled = settling.await;
            settled.map_err(|_: JsValue| Error::Browser {
                call: "HTMLImageElement.onerror",
                message: "the image could not be decoded".into(),
            })?;
            Ok(Image {
                width: size(element.natural_width(), element.width()),
                height: size(element.natural_height(), element.height()),
                element,
            })
        })
    }

    /// `naturalWidth || width`, as `main` reads it.
    fn size(natural: u32, laid_out: u32) -> u32 {
        if natural == 0 { laid_out } else { natural }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    #[test]
    fn decoding_is_unsupported_on_the_host() {
        let mut decoding = pin!(decode(b"not an image", "image/png"));
        let mut context = Context::from_waker(Waker::noop());
        assert_eq!(
            decoding.as_mut().poll(&mut context),
            Poll::Ready(Err(Error::Unsupported))
        );
    }

    #[test]
    fn an_image_knows_its_size() {
        let image = Image::host(3, 2);
        assert_eq!((image.width(), image.height()), (3, 2));
    }
}
