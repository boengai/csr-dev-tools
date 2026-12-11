//! The PDF the cards make, `main`'s `imagesToPdf` over the cards' files: what
//! `use_pdf_compile` runs.

use logic_image_pdf::{Added, Kind, Layout, Pdf, Rotation};
use platform::file::FileRef;
use ui::kits::sortable_pdf::{Compiled, PdfBytes};

/// Where an image's bytes come from. A stand-in reads them in the tests.
pub(crate) trait Read {
    /// The bytes, or what the person is told of a file that cannot be read.
    async fn read(&self) -> Result<Vec<u8>, String>;

    /// Whether the browser decodes the data of the JPEG `bytes`. An `<img>`
    /// draws part of a file that is cut off, so the bytes are asked of the
    /// browser's decoder, as `main` does. A page with no decoder to ask passes.
    async fn decodes_jpeg(&self, bytes: &[u8]) -> bool;
}

impl Read for FileRef {
    async fn read(&self) -> Result<Vec<u8>, String> {
        FileRef::read(self).await.map_err(|error| message(&error))
    }

    async fn decodes_jpeg(&self, bytes: &[u8]) -> bool {
        matches!(
            platform::image::decodes(bytes, "image/jpeg").await,
            Ok(()) | Err(platform::Error::Unsupported)
        )
    }
}

/// What `main` says of a file the browser will not read: the exception's own
/// message, without the name that `platform` puts before it.
pub(crate) fn message(error: &platform::Error) -> String {
    match error {
        platform::Error::Browser { message, .. } => message
            .split_once(": ")
            .map_or(message.as_str(), |(_, said)| said)
            .to_owned(),
        _ => logic_image_pdf::Error::Failed.to_string(),
    }
}

/// One card's image.
pub(crate) struct Image<F> {
    pub(crate) name: String,
    pub(crate) rotation: Rotation,
    pub(crate) file: F,
}

/// Reads the files in the cards' order, one at a time, and makes the PDF. A
/// file that cannot be used is left out and named, and the others still make
/// the PDF; a file the browser will not read is the error. Waiting for each
/// file lets the page draw between one image and the next.
pub(crate) async fn make<F: Read>(
    images: Vec<Image<F>>,
    layout: Layout,
) -> Result<Compiled, String> {
    let mut pdf = Pdf::new(layout);
    let mut skipped = Vec::new();
    for image in images {
        let bytes = image.file.read().await?;
        let Some(kind) = Kind::of(&image.name) else {
            skipped.push(image.name);
            continue;
        };
        if kind == Kind::Jpeg && !image.file.decodes_jpeg(&bytes).await {
            skipped.push(image.name);
            continue;
        }
        match pdf
            .add(kind, &bytes, image.rotation)
            .map_err(|error| error.to_string())?
        {
            Added::Yes => {}
            Added::Skipped => skipped.push(image.name),
        }
    }
    let bytes = pdf.finish().map_err(|error| error.to_string())?;
    Ok(Compiled {
        bytes: PdfBytes::new(bytes),
        skipped,
    })
}
