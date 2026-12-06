//! The bytes of a compiled PDF.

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
