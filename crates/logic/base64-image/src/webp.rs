//! A WebP's size: from the first chunk, and for the extended format from the
//! canvas, once the chunks before the image's are whole, and equal to the
//! image's own if that is in the bytes. A browser reads no further to load the
//! image. A RIFF size that ends the file early cuts the bytes there.

use crate::bytes::{le16, le24, le32, slice};

/// The first chunk's header follows `RIFF`, its length and `WEBP`.
const FIRST_CHUNK: usize = 12;

pub(crate) fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    // The RIFF size counts what follows it, and may be less than the file.
    let riff = usize::try_from(le32(bytes, 4)?).ok()?;
    let bytes = bytes.get(..riff.saturating_add(8).min(bytes.len()))?;
    let size = usize::try_from(le32(bytes, FIRST_CHUNK + 4)?).ok()?;
    let body = bytes.get(FIRST_CHUNK + 8..)?;
    match slice(bytes, FIRST_CHUNK, 4)? {
        b"VP8 " => lossy(body, size),
        b"VP8L" => lossless(body),
        b"VP8X" => extended(bytes, body, size),
        _ => None,
    }
}

/// A key frame that is shown, in a profile that exists, its first partition
/// within the chunk, the start code, and 14 bits each of width and height (a
/// side of none is no image, which `raster` refuses).
fn lossy(body: &[u8], chunk: usize) -> Option<(u32, u32)> {
    let tag = le24(body, 0)?;
    let (key_frame, profile, shown, partition) =
        (tag & 1 == 0, (tag >> 1) & 7, (tag >> 4) & 1, tag >> 5);
    let partition_fits = usize::try_from(partition).is_ok_and(|partition| partition < chunk);
    if !(key_frame && profile <= 3 && shown == 1 && partition_fits)
        || slice(body, 3, 3)? != [0x9d, 0x01, 0x2a]
    {
        return None;
    }
    let side = |at: usize| Some(u32::from(le16(body, at)?) & 0x3fff);
    let (width, height) = (side(6)?, side(8)?);
    Some((width, height))
}

/// The signature byte, then 14 bits each of width and height, less one.
fn lossless(body: &[u8]) -> Option<(u32, u32)> {
    if *body.first()? != 0x2f {
        return None;
    }
    let bits = le32(body, 1)?;
    Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
}

/// The canvas, less one in 24 bits each, and the chunks up to the first of the
/// image: its alpha, its frame or its data. The image's own size, if its header
/// is in the bytes, is the canvas's.
fn extended(bytes: &[u8], body: &[u8], size: usize) -> Option<(u32, u32)> {
    let canvas = (
        le24(body, 4)?.checked_add(1)?,
        le24(body, 7)?.checked_add(1)?,
    );
    // `usize` is 32 bits in WebAssembly: no offset may be added unchecked.
    let mut at = (FIRST_CHUNK + 8).checked_add(size)?;
    // Each chunk is at least eight bytes, so no more than this many are read.
    for _ in 0..bytes.len() {
        at = at.checked_add(at & 1)?;
        let length = usize::try_from(le32(bytes, at.checked_add(4)?)?).ok()?;
        match slice(bytes, at, 4)? {
            b"ANMF" => return Some(canvas),
            b"VP8 " | b"VP8L" => return same(canvas, image_at(bytes, at)),
            // The alpha comes before the lossy image it belongs to.
            b"ALPH" => {
                at = at.checked_add(8)?.checked_add(length)?;
                at = at.checked_add(at & 1)?;
                return same(canvas, image_at(bytes, at));
            }
            _ => {
                at = at.checked_add(8)?.checked_add(length)?;
                bytes.get(..at)?;
            }
        }
    }
    None
}

/// The size in the image chunk at `at`, if it is one and its header is whole.
fn image_at(bytes: &[u8], at: usize) -> Option<(u32, u32)> {
    let length = usize::try_from(le32(bytes, at.checked_add(4)?)?).ok()?;
    let data = bytes.get(at.checked_add(8)?..)?;
    match slice(bytes, at, 4)? {
        b"VP8 " => lossy(data, length),
        b"VP8L" => lossless(data),
        _ => None,
    }
}

/// The canvas, if the image's size is not found or is the canvas's.
fn same(canvas: (u32, u32), image: Option<(u32, u32)>) -> Option<(u32, u32)> {
    match image {
        Some(size) if size != canvas => None,
        _ => Some(canvas),
    }
}
