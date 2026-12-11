//! What the PDF did with a file. An error is the whole PDF failing, which no
//! test of a file that is only left out expects.

use crate::{Added, Kind, Pdf, Rotation};

pub(crate) fn add(pdf: &mut Pdf, kind: Kind, bytes: impl AsRef<[u8]>, rotation: Rotation) -> Added {
    pdf.add(kind, bytes.as_ref(), rotation)
        .unwrap_or_else(|error| panic!("the whole PDF fails: {error}"))
}
