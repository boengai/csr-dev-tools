//! A JPEG's size: the frame header, which must come before the first scan's
//! header (`SOS`), whose parameters a browser reads whole before it loads the
//! image.

use crate::bytes::{be16, slice};
use crate::exif;

/// The most `libjpeg` reads for a width or a height.
const MAX_SIDE: u16 = 65_500;

const START_OF_SCAN: u8 = 0xda;

pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2_usize;
    let mut size = None;
    let mut turned = None;
    // Each marker is at least two bytes, so no more than this many are read.
    for _ in 0..bytes.len() {
        // Bytes before a marker are skipped, and any number of `0xff` fill.
        at += bytes.get(at..)?.iter().position(|&byte| byte == 0xff)?;
        at += bytes.get(at..)?.iter().position(|&byte| byte != 0xff)?;
        let marker = *bytes.get(at)?;
        at += 1;
        match marker {
            // A stuffed zero, a temporary marker and a restart carry nothing.
            0x00 | 0x01 | 0xd0..=0xd7 => {}
            // A second start of image, or the end before any scan.
            0xd8 | 0xd9 => return None,
            _ => {
                let length = usize::from(be16(bytes, at)?);
                let segment = slice(bytes, at, length)?;
                if length < 2 {
                    return None;
                }
                match marker {
                    START_OF_SCAN => {
                        return size.map(|(width, height)| {
                            if turned == Some(true) {
                                (height, width)
                            } else {
                                (width, height)
                            }
                        });
                    }
                    // The first EXIF block is the one a browser reads.
                    0xe1 if turned.is_none() => {
                        turned = segment.get(2..)?.strip_prefix(b"Exif\0\0").map(exif::turns);
                    }
                    0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                        if size.is_some() {
                            return None;
                        }
                        size = Some(frame(marker, segment)?);
                    }
                    _ => {}
                }
                at += length;
            }
        }
    }
    None
}

/// The size of a frame header: 8 or 12 bits of precision, the height, the width
/// and a component count that its length fits, in a frame that is not
/// differential, which a browser does not load.
fn frame(marker: u8, segment: &[u8]) -> Option<(u32, u32)> {
    let precision = *segment.get(2)?;
    let components = usize::from(*segment.get(7)?);
    let (height, width) = (be16(segment, 3)?, be16(segment, 5)?);
    let differential = matches!(marker, 0xc5..=0xc7 | 0xcd..=0xcf);
    let fits = components > 0 && segment.len() == 8 + 3 * components;
    let sides = 1..=MAX_SIDE;
    (!differential
        && matches!(precision, 8 | 12)
        && fits
        && sides.contains(&width)
        && sides.contains(&height))
    .then_some((u32::from(width), u32::from(height)))
}
