//! The orientation an Exif block holds, which a browser applies to a JPEG it
//! draws and a PDF has to apply itself.

use crate::bytes::{be16, be32, has};

/// The tag of the orientation, and the type and count it is written with: one
/// `SHORT`, held in the entry itself.
const TAG: u16 = 0x0112;
const SHORT: u16 = 3;

/// A reader of the block's numbers, in the byte order its header names.
struct Order<'a> {
    tiff: &'a [u8],
    little: bool,
}

impl Order<'_> {
    fn u16(&self, at: usize) -> Option<u16> {
        let big = be16(self.tiff, at)?;
        Some(if self.little { big.swap_bytes() } else { big })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let big = be32(self.tiff, at)?;
        Some(if self.little { big.swap_bytes() } else { big })
    }
}

/// The orientation, 1 to 8, in `tiff`: the block after an Exif segment's
/// `Exif\0\0`. Anything unreadable, or out of range, is 1: upright.
pub(crate) fn orientation(tiff: &[u8]) -> u8 {
    read(tiff).unwrap_or(1)
}

fn read(tiff: &[u8]) -> Option<u8> {
    let little = has(tiff, 0, b"II");
    if !little && !has(tiff, 0, b"MM") {
        return None;
    }
    let order = Order { tiff, little };
    if order.u16(2)? != 42 {
        return None;
    }
    let ifd = usize::try_from(order.u32(4)?).ok()?;
    let count = usize::from(order.u16(ifd)?);
    for index in 0..count {
        let entry = ifd.checked_add(2)?.checked_add(index.checked_mul(12)?)?;
        // An entry is 12 bytes: tag, type, count, value.
        if entry.checked_add(12)? > tiff.len() {
            return None;
        }
        if order.u16(entry)? == TAG {
            let value = order.u16(entry + 8)?;
            let held = order.u16(entry + 2)? == SHORT && order.u32(entry + 4)? == 1;
            return if held && (1..=8).contains(&value) {
                u8::try_from(value).ok()
            } else {
                None
            };
        }
    }
    None
}

#[cfg(test)]
mod tests;
