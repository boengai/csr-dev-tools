//! A JPEG, whose own bytes go in the PDF. pdf-lib reads only its header, and
//! what it says of a header it cannot use is `main`'s message, so the same walk
//! is made here before krilla takes the file.

use krilla::image::Image;

use crate::Error;

/// The widest and tallest JPEG that krilla's reader takes.
const MAX_SIDE: u16 = 16_384;

/// `DataView`'s message for a read past the end of a file.
const SHORT: Error = Error::Jpeg("Offset is outside the bounds of the DataView");

/// The sides of the first frame the header declares.
fn frame_sides(bytes: &[u8]) -> Result<(u16, u16), Error> {
    let word = |at: usize| match bytes.get(at..at + 2) {
        Some(&[high, low]) => Ok(u16::from_be_bytes([high, low])),
        _ => Err(SHORT),
    };
    if word(0)? != 0xFFD8 {
        return Err(Error::Jpeg("SOI not found in JPEG"));
    }
    let mut at = 2;
    loop {
        if at >= bytes.len() {
            return Err(Error::Jpeg("Invalid JPEG"));
        }
        let marker = word(at)?;
        // Each turn moves on by the marker at least, so the walk ends.
        at = at.saturating_add(2);
        // The start of a frame, of any coding but the tables' own marker.
        if (0xFFC0..=0xFFCF).contains(&marker) && marker != 0xFFC4 {
            break;
        }
        at = at.saturating_add(usize::from(word(at)?));
    }
    // The frame's length and its bits per sample come first.
    let height = word(at + 3)?;
    let width = word(at + 5)?;
    match bytes.get(at + 7) {
        Some(1 | 3 | 4) => Ok((width, height)),
        Some(_) => Err(Error::Jpeg("Unknown JPEG channel.")),
        None => Err(SHORT),
    }
}

pub(crate) fn image(bytes: Vec<u8>) -> Result<Image, Error> {
    let (width, height) = frame_sides(&bytes)?;
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(Error::TooLarge {
            width: width.into(),
            height: height.into(),
        });
    }
    // With no profile of its own to embed: pdf-lib embeds none.
    Image::from_jpeg_with_icc(bytes.into(), None, false).map_err(|_| Error::Failed)
}

#[cfg(test)]
mod tests;
