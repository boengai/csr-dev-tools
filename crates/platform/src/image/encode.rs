//! Encoding a canvas to the bytes of an image file: `toBlob`.

use super::Canvas;
use crate::Error;

/// A format `toBlob` is asked for. Only a browser's own encoders work: PNG
/// and JPEG always, WebP and AVIF in some, and a type it cannot encode comes
/// back as PNG. GIF and BMP are in the list because `main` offers them, and
/// get that fallback in every browser. [`Encoded::mime_type`] says what the
/// browser really wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Webp,
    Avif,
    Gif,
    Bmp,
}

impl Format {
    /// Every format, in the order `main` probes them
    /// (`ENCODABLE_FORMAT_CANDIDATES`).
    pub const ALL: [Self; 6] = [
        Self::Png,
        Self::Jpeg,
        Self::Webp,
        Self::Gif,
        Self::Bmp,
        Self::Avif,
    ];

    /// The format whose type is `mime_type`, spelt whole and as
    /// [`Format::mime_type`] spells it; `None` for any other.
    pub fn from_mime_type(mime_type: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|format| format.mime_type() == mime_type)
    }

    /// The type `toBlob` is asked for.
    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Avif => "image/avif",
            Self::Gif => "image/gif",
            Self::Bmp => "image/bmp",
        }
    }

    /// The quality `toBlob` is given: only for the lossy formats, and clamped
    /// to 0 to 1 as `main` does. `None` leaves it to the browser's default.
    #[cfg(any(target_arch = "wasm32", test))]
    fn quality(self, quality: Option<f64>) -> Option<f64> {
        match self {
            Self::Jpeg | Self::Webp | Self::Avif => quality
                .filter(|quality| !quality.is_nan())
                .map(|quality| quality.clamp(0.0, 1.0)),
            Self::Png | Self::Gif | Self::Bmp => None,
        }
    }
}

/// The formats this browser writes, `main`'s `detectEncodableImageFormats`, in
/// [`Format::ALL`] order. A type it cannot write comes back from `toBlob` as
/// PNG, so each is asked of a canvas of one pixel and kept if the file is of
/// the type asked for. Where there is no browser, none is.
pub async fn writable_formats() -> Vec<Format> {
    let mut found = Vec::new();
    for format in Format::ALL {
        let Ok(canvas) = Canvas::new(1, 1) else {
            continue;
        };
        let written = canvas.encode(format, None).await;
        if written.is_ok_and(|file| file.mime_type == format.mime_type()) {
            found.push(format);
        }
    }
    found
}

/// The file `toBlob` wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Encoded {
    /// The type the browser wrote, which is not the one asked for when it
    /// cannot encode that one.
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

impl Canvas {
    /// The canvas as an image file of `format`, by `toBlob`. `quality`, 0 to
    /// 1, means something only to a lossy format, and is dropped for the rest.
    /// A canvas that taints, or that is too large to encode, is
    /// [`Error::Browser`].
    pub fn encode(
        &self,
        format: Format,
        quality: Option<f64>,
    ) -> impl Future<Output = Result<Encoded, Error>> + use<> {
        #[cfg(target_arch = "wasm32")]
        {
            self.to_blob(format.mime_type(), format.quality(quality))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (self, format, quality);
            std::future::ready(Err(Error::Unsupported))
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Canvas {
    fn to_blob(
        &self,
        mime_type: &'static str,
        quality: Option<f64>,
    ) -> impl Future<Output = Result<Encoded, Error>> + use<> {
        use js_sys::Promise;
        use wasm_bindgen::JsValue;

        let element = self.element().clone();
        let quality = quality.map_or(JsValue::UNDEFINED, JsValue::from_f64);
        // `toBlob` calls back with the blob, or with null, and throws for a
        // tainted canvas: either settles the promise.
        let promise = Promise::new(&mut |resolve, reject| {
            if let Err(thrown) =
                element.to_blob_with_type_and_encoder_options(&resolve, mime_type, &quality)
            {
                drop(reject.call1(&JsValue::NULL, &thrown));
            }
        });
        let settling = crate::promise::settle(&promise);
        async move {
            let value = settling
                .await
                .map_err(Error::thrown("HTMLCanvasElement.toBlob"))?;
            blob_bytes(value).await
        }
    }
}

#[cfg(target_arch = "wasm32")]
async fn blob_bytes(value: wasm_bindgen::JsValue) -> Result<Encoded, Error> {
    use wasm_bindgen::JsCast;

    let blob: web_sys::Blob = value.dyn_into().map_err(|_| Error::Browser {
        call: "HTMLCanvasElement.toBlob",
        message: "no image came back".into(),
    })?;
    let buffer = crate::promise::settle(&blob.array_buffer())
        .await
        .map_err(Error::thrown("Blob.arrayBuffer"))?;
    Ok(Encoded {
        mime_type: blob.type_(),
        bytes: js_sys::Uint8Array::new(&buffer).to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_format_asks_for_its_own_type() {
        let formats = [
            Format::Png,
            Format::Jpeg,
            Format::Webp,
            Format::Avif,
            Format::Gif,
            Format::Bmp,
        ];
        assert_eq!(
            formats.map(Format::mime_type),
            [
                "image/png",
                "image/jpeg",
                "image/webp",
                "image/avif",
                "image/gif",
                "image/bmp"
            ]
        );
    }

    #[test]
    fn the_formats_are_in_the_order_main_probes_them() {
        assert_eq!(
            Format::ALL.map(Format::mime_type),
            [
                "image/png",
                "image/jpeg",
                "image/webp",
                "image/gif",
                "image/bmp",
                "image/avif"
            ]
        );
    }

    #[test]
    fn a_format_is_found_by_its_whole_type() {
        for format in Format::ALL {
            assert_eq!(Format::from_mime_type(format.mime_type()), Some(format));
        }
        for other in ["image/PNG", "png", "", "image/svg+xml", "image/png "] {
            assert_eq!(Format::from_mime_type(other), None, "{other:?}");
        }
    }

    #[test]
    fn where_there_is_no_browser_none_is_writable() {
        let mut probe = std::pin::pin!(writable_formats());
        let std::task::Poll::Ready(found) = probe
            .as_mut()
            .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
        else {
            unreachable!("with no browser nothing waits")
        };
        assert_eq!(found, []);
    }

    #[test]
    fn only_a_lossy_format_takes_a_quality() {
        for format in [Format::Jpeg, Format::Webp, Format::Avif] {
            assert_eq!(format.quality(Some(0.8)), Some(0.8));
        }
        for format in [Format::Png, Format::Gif, Format::Bmp] {
            assert_eq!(format.quality(Some(0.8)), None);
        }
    }

    #[test]
    fn quality_is_clamped_and_left_to_the_browser_when_absent_or_nan() {
        assert_eq!(Format::Jpeg.quality(Some(1.7)), Some(1.0));
        assert_eq!(Format::Jpeg.quality(Some(-0.2)), Some(0.0));
        assert_eq!(Format::Jpeg.quality(None), None);
        assert_eq!(Format::Webp.quality(Some(f64::NAN)), None);
    }
}
