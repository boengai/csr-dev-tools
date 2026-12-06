//! The PDF the cards make, `main`'s `imagesToPdf` over the cards' files: what
//! `use_pdf_compile` runs.

use logic_image_pdf::{Kind, Layout, Pdf, Rotation};
use platform::file::FileRef;
use ui::kits::sortable_pdf::{Compiled, PdfBytes};

/// Where an image's bytes come from. A stand-in reads them in the tests.
pub(crate) trait Read {
    /// The bytes, or what the person is told of a file that cannot be read.
    async fn read(&self) -> Result<Vec<u8>, String>;
}

impl Read for FileRef {
    async fn read(&self) -> Result<Vec<u8>, String> {
        FileRef::read(self).await.map_err(|error| message(&error))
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

/// Reads the files in the cards' order, one at a time, and makes the PDF. The
/// first file that cannot be used is the error. Waiting for each file lets the
/// page draw between one image and the next.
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
        pdf.add(kind, bytes, image.rotation)
            .map_err(|error| error.to_string())?;
    }
    let bytes = pdf.finish().map_err(|error| error.to_string())?;
    Ok(Compiled {
        bytes: PdfBytes::new(bytes),
        skipped,
    })
}
