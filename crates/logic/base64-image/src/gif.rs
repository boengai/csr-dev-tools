//! A GIF's size: the screen's, or the first image's if that reaches further,
//! which is what a browser draws. It reads up to that image's descriptor, which
//! is as far as it reads to load the image.

use crate::bytes::le16;

/// The extension block's and the image descriptor's first bytes.
const EXTENSION: u8 = 0x21;
const IMAGE: u8 = 0x2c;

pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let (screen_width, screen_height) = (le16(bytes, 6)?, le16(bytes, 8)?);
    let flags = *bytes.get(10)?;
    let mut at = 13_usize;
    if flags & 0x80 != 0 {
        // The global colour table: 2 to the power of its size, plus one, colours.
        at += 3 * (2_usize << (flags & 7));
    }
    // Each block is at least two bytes, so no more than this many are read.
    for _ in 0..bytes.len() {
        match *bytes.get(at)? {
            EXTENSION => {
                at += 2;
                // Sub-blocks, each with its length first, up to an empty one.
                for _ in 0..bytes.len() {
                    let length = usize::from(*bytes.get(at)?);
                    at += 1;
                    if length == 0 {
                        break;
                    }
                    at += length;
                    bytes.get(..at)?;
                }
            }
            IMAGE => {
                let reach = |offset: u16, side: u16| u32::from(offset) + u32::from(side);
                let width = reach(le16(bytes, at + 1)?, le16(bytes, at + 5)?);
                let height = reach(le16(bytes, at + 3)?, le16(bytes, at + 7)?);
                return Some((
                    width.max(u32::from(screen_width)),
                    height.max(u32::from(screen_height)),
                ));
            }
            _ => return None,
        }
    }
    None
}
