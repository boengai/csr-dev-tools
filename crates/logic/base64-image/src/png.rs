//! A PNG's size: its signature, the header chunk (checked as `libpng` checks
//! it), and a chunk of image data after it, which is as far as a browser reads
//! to load the image.

use crate::bytes::{be32, slice};
use crate::exif;

pub(crate) const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// The largest width or height `libpng` reads by default.
const MAX_SIDE: u32 = 1_000_000;

/// The header chunk: its length, its name, its 13 bytes and their checksum.
const HEADER_CHUNK: usize = 25;

pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let chunks = bytes.get(SIGNATURE.len()..)?;
    let (width, height) = header(chunks)?;
    let turned = turned_before_data(chunks.get(HEADER_CHUNK..)?)?;
    Some(if turned {
        (height, width)
    } else {
        (width, height)
    })
}

/// The size in the header chunk, which must be the first, 13 bytes long, with a
/// checksum that is right and a bit depth, colour type and methods that PNG has.
fn header(chunks: &[u8]) -> Option<(u32, u32)> {
    if be32(chunks, 0)? != 13 || slice(chunks, 4, 4)? != b"IHDR" {
        return None;
    }
    let body = slice(chunks, 8, 13)?;
    if crc32(slice(chunks, 4, 17)?) != be32(chunks, 21)? {
        return None;
    }
    let (width, height) = (be32(body, 0)?, be32(body, 4)?);
    let &[depth, colour, compression, filter, interlace] = body.get(8..)? else {
        return None;
    };
    let allowed = match colour {
        0 => matches!(depth, 1 | 2 | 4 | 8 | 16),
        3 => matches!(depth, 1 | 2 | 4 | 8),
        2 | 4 | 6 => matches!(depth, 8 | 16),
        _ => false,
    };
    let sides = 1..=MAX_SIDE;
    (allowed
        && compression == 0
        && filter == 0
        && interlace <= 1
        && sides.contains(&width)
        && sides.contains(&height))
    .then_some((width, height))
}

/// Whether an EXIF chunk before the first chunk of image data (`IDAT`) turns the
/// image by a quarter, or `None` if no `IDAT` starts before the data ends or an
/// `IEND` comes: each chunk before it is whole.
fn turned_before_data(mut chunks: &[u8]) -> Option<bool> {
    let mut turned = false;
    // Each chunk is at least twelve bytes, so no more than this many are read.
    for _ in 0..chunks.len() {
        let (length, name) = (be32(chunks, 0)?, slice(chunks, 4, 4)?);
        match name {
            b"IDAT" => return Some(turned),
            b"IEND" => return None,
            b"eXIf" => {
                let body = slice(chunks, 8, usize::try_from(length).ok()?)?;
                turned = turned || exif::turns(body);
            }
            _ => {}
        }
        let whole = usize::try_from(length).ok()?.checked_add(12)?;
        chunks = chunks.get(whole..)?;
    }
    None
}

/// The CRC-32 of the PNG standard.
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}
