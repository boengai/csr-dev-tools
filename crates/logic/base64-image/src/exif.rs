//! The orientation in an EXIF block, which a browser draws turned: with a turn
//! of a quarter, the image's width is its height.

use crate::bytes::{be16, be32, le16, le32};

/// The tag of the orientation, whose value is a short from 1 to 8.
const ORIENTATION: u16 = 0x112;

/// Whether the first directory of the TIFF block `tiff` has an orientation that
/// turns the image by a quarter (5 to 8), and none of an orientation that is
/// missing, is out of range or is in a block that is cut short.
pub(crate) fn turns(tiff: &[u8]) -> bool {
    let big = match tiff.get(..2) {
        Some(b"MM") => true,
        Some(b"II") => false,
        _ => return false,
    };
    let short = |at: usize| if big { be16(tiff, at) } else { le16(tiff, at) };
    let long = |at: usize| if big { be32(tiff, at) } else { le32(tiff, at) };
    let orientation = || -> Option<u16> {
        if short(2)? != 42 {
            return None;
        }
        let directory = usize::try_from(long(4)?).ok()?;
        // The entries that start in the block: a count that overstates them
        // costs nothing, however many such blocks there are.
        let entries = (0..usize::from(short(directory)?)).map_while(|entry| {
            let at = directory.checked_add(2 + 12 * entry)?;
            (at.checked_add(10)? <= tiff.len()).then_some(at)
        });
        entries
            .into_iter()
            .find_map(|at| (short(at)? == ORIENTATION).then(|| short(at.checked_add(8)?))?)
    };
    matches!(orientation(), Some(5..=8))
}
