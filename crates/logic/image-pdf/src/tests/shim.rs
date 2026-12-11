//! What the PDF did with a file. An error is the whole PDF failing, which no
//! test of a file that is only left out expects.

use crate::{Kind, Pdf, Rotation};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Added {
    Yes,
    Skipped,
}

pub(crate) fn add(pdf: &mut Pdf, kind: Kind, bytes: Vec<u8>, rotation: Rotation) -> Added {
    match pdf.add(kind, bytes, rotation) {
        Ok(()) => Added::Yes,
        Err(error) => panic!("the whole PDF fails: {error}"),
    }
}
