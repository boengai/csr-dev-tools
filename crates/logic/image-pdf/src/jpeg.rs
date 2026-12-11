//! A JPEG, whose own bytes go in the PDF. Its header is read in one linear walk,
//! after `main`'s `readJpeg`: the frame, the Exif orientation and the colour
//! profile, and at least one byte of scan data behind the scan header. A file
//! that is not one krilla can embed is left out of the PDF, and the browser is
//! asked by the Tool whether its data decodes.

use std::ops::Range;

use krilla::Data;
use krilla::image::Image;

use crate::bytes::{be16, has};
use crate::{Error, Taken, exif, icc};

/// The widest and tallest JPEG that krilla's reader takes.
const MAX_SIDE: u16 = 16_384;

/// Baseline, extended sequential and progressive Huffman DCT: what browsers
/// decode and what the PDF's `DCTDecode` filter reads.
const FRAMES: [u8; 3] = [0xC0, 0xC1, 0xC2];
/// Markers a header walk would mistake for the frame's: the lossless, the
/// arithmetic and the arithmetic-conditioning segments.
const DECOYS: [u8; 2] = [0xC8, 0xCC];

/// What a JPEG's header says.
struct Header {
    /// The file with the `0xFF` fill bytes of its header dropped.
    bytes: Vec<u8>,
    width: u16,
    height: u16,
    components: u8,
    orientation: u8,
    icc: Option<Vec<u8>>,
}

/// A marker with no length and no payload.
fn standalone(marker: u8) -> bool {
    marker == 0x01 || (0xD0..=0xD8).contains(&marker)
}

/// The APP2 `ICC_PROFILE` chunks met so far: the place of each in the profile
/// and the span of its bytes. Two vectors and not a map: a `BTreeMap`'s node
/// code is generic, and it landed in the main module of every page (+640 B).
#[derive(Default)]
struct Chunks {
    seqs: Vec<u8>,
    spans: Vec<Range<usize>>,
    count: u8,
    broken: bool,
}

impl Chunks {
    /// Notes the chunk of the segment whose payload is `segment`, which begins
    /// at `payload` in the file, if it is one.
    fn note(&mut self, segment: &[u8], payload: usize) {
        let (Some(&seq), Some(&total)) = (segment.get(12), segment.get(13)) else {
            return;
        };
        if !segment.starts_with(b"ICC_PROFILE\0") {
            return;
        }
        self.broken |=
            seq == 0 || self.seqs.contains(&seq) || (self.count != 0 && self.count != total);
        self.count = total;
        self.seqs.push(seq);
        self.spans.push(payload + 14..payload + segment.len());
    }

    /// The profile, joined in order, or `None` when a chunk is missing.
    fn join(self, bytes: &[u8]) -> Option<Vec<u8>> {
        if self.broken || self.count == 0 || self.seqs.len() != usize::from(self.count) {
            return None;
        }
        let mut profile = Vec::new();
        for seq in 1..=self.count {
            let at = self.seqs.iter().position(|each| *each == seq)?;
            profile.extend_from_slice(bytes.get(self.spans.get(at)?.clone())?);
        }
        Some(profile)
    }
}

/// The frame a SOF segment declares, as `(width, height, components)`.
fn frame(bytes: &[u8], payload: usize, length: usize) -> Option<(u16, u16, u8)> {
    let components = *bytes.get(payload + 5)?;
    let height = be16(bytes, payload + 1)?;
    let width = be16(bytes, payload + 3)?;
    let sound = bytes.get(payload) == Some(&8)
        && width >= 1
        && height >= 1
        && matches!(components, 1 | 3 | 4)
        && length == 8 + 3 * usize::from(components);
    sound.then_some((width, height, components))
}

/// The header parts of `bytes` that were kept, then the scan data from
/// `scan_start`: the file with the `0xFF` fill bytes of its header dropped.
fn rebuilt(bytes: &[u8], kept: &[Range<usize>], scan_start: usize) -> Vec<u8> {
    let mut cleaned = Vec::with_capacity(bytes.len());
    for part in kept {
        cleaned.extend_from_slice(&bytes[part.clone()]);
    }
    cleaned.extend_from_slice(&bytes[scan_start..]);
    cleaned
}

/// Whether at least one byte that is not just the closing EOI stands behind the
/// scan header, which ends at `scan_start`.
fn has_scan_data(bytes: &[u8], scan_start: usize) -> bool {
    let n = bytes.len();
    let eoi = if has(bytes, n - 2, &[0xFF, 0xD9]) {
        2
    } else {
        0
    };
    (n - scan_start).saturating_sub(eoi) >= 1
}

/// Reads the header of `bytes`, or `None` for a file that is not a JPEG that
/// can be embedded.
fn read(bytes: &[u8]) -> Option<Header> {
    let n = bytes.len();
    if !has(bytes, 0, &[0xFF, 0xD8]) {
        return None;
    }
    let mut size = None;
    let mut orientation = 1;
    let mut saw_exif = false;
    let mut chunks = Chunks::default();
    // The parts of the header that are kept: the segments, without fill bytes.
    let mut kept: Vec<Range<usize>> = std::iter::once(0..2).collect();
    let mut pos = 2;
    // A segment takes two bytes at least, so no walk is longer than `n`.
    let scan_start = 'walk: {
        for _ in 0..n {
            // Any number of 0xFF may precede a marker's own.
            let fill = bytes
                .get(pos..)?
                .iter()
                .take_while(|byte| **byte == 0xFF)
                .count();
            if fill == 0 {
                return None;
            }
            pos += fill - 1;
            let marker = *bytes.get(pos + 1)?;
            if marker == 0 {
                return None;
            }
            if standalone(marker) {
                if marker == 0xD8 {
                    return None;
                }
                kept.push(pos..pos + 2);
                pos += 2;
                continue;
            }
            if marker == 0xD9 || DECOYS.contains(&marker) {
                return None;
            }
            let length = usize::from(be16(bytes, pos + 2)?);
            let end = pos + 2 + length;
            bytes.get(pos..end)?;
            if length < 2 {
                return None;
            }
            let payload = pos + 4;
            if marker == 0xDA {
                size?;
                kept.push(pos..end);
                break 'walk end;
            }
            if FRAMES.contains(&marker) {
                if size.is_some() {
                    return None;
                }
                size = Some(frame(bytes, payload, length)?);
            } else if marker == 0xE1 && !saw_exif && has(bytes, payload, b"Exif\0\0") {
                saw_exif = true;
                orientation = bytes.get(payload + 6..end).map_or(1, exif::orientation);
            } else if marker == 0xE2 {
                chunks.note(&bytes[payload..end], payload);
            }
            kept.push(pos..end);
            pos = end;
        }
        return None;
    };

    let (width, height, components) = size?;
    if !has_scan_data(bytes, scan_start) {
        return None;
    }
    let icc = chunks.join(bytes);
    Some(Header {
        bytes: rebuilt(bytes, &kept, scan_start),
        width,
        height,
        components,
        orientation,
        icc,
    })
}

/// The image of a JPEG of at most `room` of the PDF's allowance, `Ok(None)`
/// for a file that cannot be used.
pub(crate) fn image(bytes: &[u8], room: u64) -> Result<Option<Taken>, Error> {
    let Some(header) = read(bytes) else {
        return Ok(None);
    };
    if header.width > MAX_SIDE || header.height > MAX_SIDE {
        return Err(Error::TooLarge {
            width: header.width.into(),
            height: header.height.into(),
        });
    }
    let cost = u64::try_from(header.bytes.len()).unwrap_or(u64::MAX) / 2;
    if cost > room {
        return Err(Error::TooLargeTogether);
    }
    let profile = header
        .icc
        .filter(|profile| icc::is_usable(profile, header.components))
        .map(Data::from);
    // krilla's reader may refuse what this one accepts: the file is left out.
    let Ok(image) = Image::from_jpeg_with_icc(header.bytes.into(), profile, false) else {
        return Ok(None);
    };
    Ok(Some(Taken {
        image,
        orientation: header.orientation,
        cost,
    }))
}

#[cfg(test)]
mod tests;
