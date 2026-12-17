//! The bytes of a compiled PDF.

use std::ops::Deref;
use std::rc::Rc;

/// The bytes a Tool compiled. The download and the preview hold the same
/// buffer, and a preview draws again when it is given another one: two buffers
/// are the same when they are the one allocation, as `main` compares them by
/// identity, since comparing every byte of a file on each render would cost more
/// than the render.
#[derive(Clone, Debug, Default)]
pub struct PdfBytes(Rc<Vec<u8>>);

impl PdfBytes {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Rc::new(bytes))
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    /// No bytes: nothing was compiled, so there is nothing to download or show.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl PartialEq for PdfBytes {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || (self.is_empty() && other.is_empty())
    }
}

/// What a compile made, as the layout shows it: the PDF, and whether it is no
/// longer the PDF of the cards on screen (`main`'s `outOfDate`, #882).
///
/// The cards are edited a frame, and then 150 ms, before the compile of the
/// edit lands. For that time the PDF is the one from before the edit, and it
/// stays on screen, but it is not to be downloaded. It reads as the
/// [`PdfBytes`] it holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompiledPdf {
    pdf: PdfBytes,
    out_of_date: bool,
}

impl CompiledPdf {
    pub fn new(pdf: PdfBytes, out_of_date: bool) -> Self {
        Self { pdf, out_of_date }
    }

    /// The PDF, for the preview, which draws again only for another buffer.
    pub fn pdf(&self) -> &PdfBytes {
        &self.pdf
    }

    /// Whether the cards have changed since this PDF was made of them.
    pub fn out_of_date(&self) -> bool {
        self.out_of_date
    }
}

impl Deref for CompiledPdf {
    type Target = PdfBytes;

    fn deref(&self) -> &PdfBytes {
        &self.pdf
    }
}

/// A PDF that is made of the cards as they are.
impl From<PdfBytes> for CompiledPdf {
    fn from(pdf: PdfBytes) -> Self {
        Self::new(pdf, false)
    }
}
