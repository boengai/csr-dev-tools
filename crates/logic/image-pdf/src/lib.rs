//! PNG and JPEG files to the pages of one PDF, `main`'s `src/utils/image-to-pdf.ts`.
//!
//! `main` makes the PDF with pdf-lib and this makes it with krilla (ADR-0033
//! §1). What goes on the page is the same: A4 portrait with a margin, each
//! image held within its place without being cut, a PNG as its 8-bit pixels, a
//! JPEG's own bytes, an RGB or grey colour profile carried with either, and a
//! JPEG's Exif orientation applied. A file that cannot be used is left out and
//! the others still make the PDF.

mod bytes;
mod exif;
mod icc;
mod jpeg;
mod layout;
mod pixels;
mod place;
mod png_check;
mod rotate;

use std::fmt;

use krilla::image::Image;
use krilla::{Document, SerializeSettings};

pub use self::layout::Layout;

/// What a file is, which `main` reads off its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Png,
    Jpeg,
}

impl Kind {
    /// `main`'s test: a name that ends in `.png`, `.jpg` or `.jpeg`, in any
    /// case.
    pub fn of(file_name: &str) -> Option<Self> {
        let lower = file_name.to_lowercase();
        let (_, extension) = lower.rsplit_once('.')?;
        match extension {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            _ => None,
        }
    }
}

/// How far a page is turned, clockwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rotation {
    #[default]
    None,
    Quarter,
    Half,
    ThreeQuarters,
}

impl Rotation {
    /// A quarter turn more.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::Quarter,
            Self::Quarter => Self::Half,
            Self::Half => Self::ThreeQuarters,
            Self::ThreeQuarters => Self::None,
        }
    }

    pub fn degrees(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Quarter => 90,
            Self::Half => 180,
            Self::ThreeQuarters => 270,
        }
    }
}

/// What became of a file given to [`Pdf::add`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// It is in the PDF.
    Yes,
    /// It is not a PNG or JPEG that can be used, or does not decode: the other
    /// files still make the PDF.
    Skipped,
}

/// Why no PDF was made. Its text is what the person is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// More pixels than can be held in the page's memory.
    TooLarge { width: u32, height: u32 },
    /// Images that can each be held, but not all at once.
    TooLargeTogether,
    /// A PDF that cannot be written, or a file that cannot be read: `main`'s
    /// words for a failure with no message of its own.
    Failed,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { width, height } => {
                write!(f, "Image is too large: {width} × {height} pixels")
            }
            Self::TooLargeTogether => f.write_str("Images are too large together"),
            Self::Failed => f.write_str("Failed to generate PDF"),
        }
    }
}

impl std::error::Error for Error {}

/// A PDF in the making: the images are added in their order, one at a time, so
/// the caller can let go of each file's bytes, and the pages are laid out at the
/// end.
pub struct Pdf {
    layout: Layout,
    images: Vec<Placed>,
    /// What can still be taken of [`ALLOWANCE`].
    room: u64,
}

/// An image of the PDF, and how it is turned.
struct Placed {
    image: Image,
    rotation: Rotation,
    /// The Exif orientation, 1 to 8.
    orientation: u8,
}

/// An image read from a file, and what it takes of the PDF's allowance.
struct Taken {
    image: Image,
    orientation: u8,
    cost: u64,
}

/// What all the images of one PDF may come to, in PNG pixels, a JPEG's byte
/// counting as half of one. A pixel that does not compress is four bytes while
/// it is held and four more in each copy of the PDF, which the writer asks for
/// in one piece of at most 2 GiB; wasm's memory ends at 4 GB. Past either the
/// page stops working, with nothing said.
const ALLOWANCE: u64 = 250_000_000;

impl Pdf {
    pub fn new(layout: Layout) -> Self {
        Self {
            layout,
            images: Vec::new(),
            room: ALLOWANCE,
        }
    }

    /// Reads one file and puts its image after the others. A file that cannot
    /// be used is [`Added::Skipped`]; one that is too large for the page's
    /// memory is the error. The grid turns each image inside its cell, and one
    /// to a page turns the page.
    pub fn add(&mut self, kind: Kind, bytes: &[u8], rotation: Rotation) -> Result<Added, Error> {
        let taken = match kind {
            Kind::Png => pixels::image(bytes, self.room)?,
            Kind::Jpeg => jpeg::image(bytes, self.room)?,
        };
        let Some(Taken {
            image,
            orientation,
            cost,
        }) = taken
        else {
            return Ok(Added::Skipped);
        };
        self.room = self.room.saturating_sub(cost);
        self.images.push(Placed {
            image,
            rotation,
            orientation,
        });
        Ok(Added::Yes)
    }

    /// The PDF's bytes, or none when no image was added, as `main` gives.
    pub fn finish(self) -> Result<Vec<u8>, Error> {
        if self.images.is_empty() {
            return Ok(Vec::new());
        }
        let mut document = Document::new_with(SerializeSettings {
            xmp_metadata: false,
            ..SerializeSettings::default()
        });
        let turned = layout::draw(&mut document, self.layout, &self.images)?;
        let mut bytes = document.finish().map_err(|_| Error::Failed)?;
        rotate::write(&mut bytes, turned)?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests;
