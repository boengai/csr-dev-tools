//! PNG and JPEG files to the pages of one PDF, `main`'s `src/utils/image-to-pdf.ts`.
//!
//! `main` makes the PDF with pdf-lib and this makes it with krilla (ADR-0033
//! §1). What goes on the page is the same: A4 portrait with a margin, each
//! image held within its place without being cut, a PNG as its 8-bit pixels
//! with no colour profile, and a JPEG's own bytes.

mod jpeg;
mod layout;
mod pixels;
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

/// Why no PDF was made. Its text is what the person is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// What pdf-lib says of the header of a JPEG it cannot embed.
    Jpeg(&'static str),
    /// pdf-lib's refusal of a PNG of more than one frame.
    Animated,
    /// More pixels than can be held in the page's memory.
    TooLarge { width: u32, height: u32 },
    /// Images that can each be held, but not all at once.
    TooLargeTogether,
    /// Any other file that cannot be read, or a PDF that cannot be written:
    /// `main`'s words for a failure with no message of its own.
    Failed,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Jpeg(message) => f.write_str(message),
            Self::Animated => f.write_str("Animated PNGs are not supported"),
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
    images: Vec<(Image, Rotation)>,
    /// What can still be taken of [`ALLOWANCE`].
    room: u64,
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

    /// Reads one file and puts its image after the others. The grid layout draws
    /// every image upright, whatever `rotation` says, as `main` does.
    pub fn add(&mut self, kind: Kind, bytes: Vec<u8>, rotation: Rotation) -> Result<(), Error> {
        let (image, cost) = match kind {
            Kind::Png => {
                let image = pixels::image(&bytes, self.room)?;
                let (width, height) = image.size();
                (image, u64::from(width).saturating_mul(u64::from(height)))
            }
            Kind::Jpeg => {
                let cost = u64::try_from(bytes.len()).unwrap_or(u64::MAX) / 2;
                if cost > self.room {
                    return Err(Error::TooLargeTogether);
                }
                (jpeg::image(bytes)?, cost)
            }
        };
        self.room = self.room.saturating_sub(cost);
        self.images.push((image, rotation));
        Ok(())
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
