//! A BMP's size: the file header and the bitmap header, with its palette if it
//! has one, which is as far as a browser reads to load the image. A negative
//! height is a bitmap stored from the top.

use crate::bytes::{le16, le32};

/// The old bitmap header, with 16-bit sides and 3-byte palette entries.
const CORE: u32 = 12;

/// The longest width a bitmap may have, and the tallest from the bottom up. One
/// stored from the top down (a negative height) has no limit but its pixels.
const MAX_SIDE: u16 = u16::MAX;

/// The bitmap header sizes a browser reads: the old one, the OS/2 ones, the
/// Windows ones and the Windows 4 and 5 ones.
fn header_size_known(size: u32) -> bool {
    matches!(
        size,
        16 | 20 | 24 | 28 | 32 | 36 | 40 | 42 | 44 | 46 | 48 | 52 | 56 | 60 | 64 | 108 | 124
    )
}

pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let header = le32(bytes, 14)?;
    if header == CORE {
        let (width, height, bits) = (le16(bytes, 18)?, le16(bytes, 20)?, le16(bytes, 24)?);
        return palette_fits(bytes, 26, 3, bits, 0)
            .then_some((u32::from(width), u32::from(height)));
    }
    if !header_size_known(header) {
        return None;
    }
    // Of a header that is longer, the sides and the first fields are read.
    let end = 14 + usize::try_from(header.min(40)).ok()?;
    bytes.get(..end)?;
    let (width, height) = (le32(bytes, 18)?, le32(bytes, 22)?);
    let bits = le16(bytes, 28)?;
    // The header of 16 bytes ends before the compression: such a bitmap has none.
    let compression = if header >= 20 { le32(bytes, 30)? } else { 0 };
    let colours = if header >= 40 {
        le32(bytes, 46).unwrap_or(0)
    } else {
        0
    };
    let width = u32::try_from(i32::from_le_bytes(width.to_le_bytes())).ok()?;
    let height = i32::from_le_bytes(height.to_le_bytes());
    // Run-length coding is for 8 and 4 bits, and bit fields for 16 and 32. The
    // 24 bit run-length coding is OS/2's, which the Windows headers do not have.
    let os2 = !matches!(header, 40 | 52 | 56 | 108 | 124);
    let coded = matches!((compression, bits), (0, _) | (1, 8) | (2, 4) | (3, 16 | 32))
        || (compression == 4 && bits == 24 && os2);
    let sides = width <= u32::from(MAX_SIDE) && height <= i32::from(MAX_SIDE);
    (coded && sides && palette_fits(bytes, end, 4, bits, colours))
        .then(|| (width, height.unsigned_abs()))
}

/// Whether the palette of a bitmap of up to 8 bits is in the bytes: one entry
/// of `entry` bytes for each of its colours, or for each `2^bits`, and a
/// bitmap of another depth has none. Only 1, 4, 8, 16, 24 and 32 bits are bitmaps.
fn palette_fits(bytes: &[u8], from: usize, entry: usize, bits: u16, colours: u32) -> bool {
    match bits {
        1 | 4 | 8 => {
            let all = 1_usize << bits;
            let used = usize::try_from(colours)
                .ok()
                .filter(|&used| used > 0)
                .map_or(all, |used| used.min(all));
            bytes.len() >= from + used * entry
        }
        16 | 24 | 32 => true,
        _ => false,
    }
}
