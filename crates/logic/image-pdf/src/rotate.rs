//! A page's `/Rotate`, which pdf-lib writes and krilla cannot. A page that is
//! to be turned is given an art box that says by how much, and that entry is
//! then written over with `/Rotate`, padded to the same length, so that no
//! object moves and the file's cross-reference table stays right.

use krilla::geom::Rect;

use crate::{Error, Rotation};

const KEY: &[u8] = b"/ArtBox";

/// The art box of a page to be turned: its width is the turn in degrees.
pub(crate) fn placeholder(rotation: Rotation) -> Result<Rect, Error> {
    Rect::from_xywh(0.0, 0.0, f32::from(rotation.degrees()), 1.0).ok_or(Error::Failed)
}

/// Writes `/Rotate` over each placeholder in `pdf`. Only the dictionaries of
/// the objects the cross-reference table names are read, never a stream, whose
/// bytes can be anything. It is an error to find other than `turned` of them:
/// a page would silently be left upright.
pub(crate) fn write(pdf: &mut [u8], turned: usize) -> Result<(), Error> {
    if turned == 0 {
        return Ok(());
    }
    let mut written = 0;
    for offset in object_offsets(pdf).ok_or(Error::Failed)? {
        let Some(object) = pdf.get_mut(offset..) else {
            return Err(Error::Failed);
        };
        let end = dictionary_end(object);
        if let Some(object) = object.get_mut(..end) {
            written += usize::from(rewrite(object));
        }
    }
    if written == turned {
        Ok(())
    } else {
        Err(Error::Failed)
    }
}

fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    bytes
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Where the text of the object that `bytes` start with ends: before its
/// stream, or at its end.
fn dictionary_end(bytes: &[u8]) -> usize {
    bytes
        .windows(6)
        .position(|window| window == b"stream" || window == b"endobj")
        .unwrap_or(bytes.len())
}

/// Writes over the placeholder of one object, if it has one.
fn rewrite(object: &mut [u8]) -> bool {
    let Some(start) = find(object, KEY) else {
        return false;
    };
    let Some(entry) = object.get_mut(start..) else {
        return false;
    };
    let Some(length) = find(entry, b"]").map(|close| close + 1) else {
        return false;
    };
    let Some(entry) = entry.get_mut(..length) else {
        return false;
    };
    let Some(degrees) = degrees(entry) else {
        return false;
    };
    let rotate = format!("/Rotate {degrees}");
    let Some((head, rest)) = entry.split_at_mut_checked(rotate.len()) else {
        return false;
    };
    head.copy_from_slice(rotate.as_bytes());
    rest.fill(b' ');
    true
}

/// The turn a placeholder says: the third of the four numbers in its brackets.
fn degrees(entry: &[u8]) -> Option<u16> {
    let (_, numbers) = std::str::from_utf8(entry).ok()?.split_once('[')?;
    let third = numbers.split_whitespace().nth(2)?;
    third.parse().ok()
}

/// The byte offset of each object in use, from the table `startxref` points at.
fn object_offsets(pdf: &[u8]) -> Option<Vec<usize>> {
    let tail = pdf.windows(9).rposition(|window| window == b"startxref")?;
    let number = std::str::from_utf8(pdf.get(tail + 9..)?).ok()?;
    let table: usize = number.split_whitespace().next()?.parse().ok()?;
    // The table is ASCII up to the `trailer` after it.
    let rest = pdf.get(table..tail)?;
    let rest = std::str::from_utf8(rest.get(..find(rest, b"trailer")?)?).ok()?;
    let offsets = rest
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (offset, _, kind) = (fields.next()?, fields.next()?, fields.next()?);
            (kind == "n").then(|| offset.parse().ok()).flatten()
        })
        .collect();
    Some(offsets)
}

#[cfg(test)]
mod tests;
