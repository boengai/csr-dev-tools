//! A PNG read in one linear pass before anything decodes it, after `main`'s
//! `readPng`: the signature, every chunk length inside the file, IHDR first and
//! sound, a palette where one is needed, at least one IDAT, an IEND, and that
//! the pixels could come out of the IDAT bytes at all (no deflate stream
//! expands by more than 1032 to 1). The decoder is not trusted with a file this
//! refuses, so a lying header is judged by what it says before a buffer of its
//! size is asked for.

use crate::bytes::{be32, has};

const SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
/// The most a chunk's length field may say.
const MAX_CHUNK: u32 = 0x7FFF_FFFF;
/// No deflate stream expands by more than 1032:1: a 258-byte match in 2 bits.
const MAX_RATIO: u128 = 1032;
/// Adam7: the first column, the first row, the column step and the row step of
/// each of the seven passes.
const ADAM7: [(u32, u32, u32, u32); 7] = [
    (0, 0, 8, 8),
    (4, 0, 8, 8),
    (0, 4, 4, 8),
    (2, 0, 4, 4),
    (0, 2, 2, 4),
    (1, 0, 2, 2),
    (0, 1, 1, 2),
];

/// The header of a PNG: its sides and what a pixel is made of.
struct Header {
    width: u32,
    height: u32,
    color_type: u8,
    bits_per_pixel: u32,
    interlaced: bool,
}

/// The depths each colour type allows, and its samples to a pixel.
fn kind(color_type: u8) -> Option<(&'static [u8], u32)> {
    match color_type {
        0 => Some((&[1, 2, 4, 8, 16], 1)),
        2 => Some((&[8, 16], 3)),
        3 => Some((&[1, 2, 4, 8], 1)),
        4 => Some((&[8, 16], 2)),
        6 => Some((&[8, 16], 4)),
        _ => None,
    }
}

fn header(data: &[u8]) -> Option<Header> {
    let width = be32(data, 0)?;
    let height = be32(data, 4)?;
    let (depth, color_type, compression, filter, interlace) = (
        *data.get(8)?,
        *data.get(9)?,
        *data.get(10)?,
        *data.get(11)?,
        *data.get(12)?,
    );
    let (depths, samples) = kind(color_type)?;
    let sound = (1..=MAX_CHUNK).contains(&width)
        && (1..=MAX_CHUNK).contains(&height)
        && depths.contains(&depth)
        && compression == 0
        && filter == 0
        && interlace <= 1;
    sound.then_some(Header {
        width,
        height,
        color_type,
        bits_per_pixel: samples * u32::from(depth),
        interlaced: interlace == 1,
    })
}

/// The bytes the IDAT stream inflates to: a filter byte and the packed pixels,
/// for each scanline.
fn raw_length(header: &Header) -> u128 {
    let row = |width: u32| 1 + (u128::from(width) * u128::from(header.bits_per_pixel)).div_ceil(8);
    if !header.interlaced {
        return row(header.width) * u128::from(header.height);
    }
    ADAM7
        .into_iter()
        .map(|(column, line, column_step, line_step)| {
            let width = header.width.saturating_sub(column).div_ceil(column_step);
            let height = header.height.saturating_sub(line).div_ceil(line_step);
            if width > 0 {
                row(width) * u128::from(height)
            } else {
                0
            }
        })
        .sum()
}

/// The chunk at `pos`: its name and data, and where the next one begins. `None`
/// when its length reaches past the file or its name is not letters.
fn chunk(bytes: &[u8], pos: usize) -> Option<(&[u8], &[u8], usize)> {
    let length = be32(bytes, pos)?;
    let name = bytes.get(pos + 4..pos + 8)?;
    let start = pos + 8;
    let end = start.checked_add(usize::try_from(length).ok()?)?;
    let data = bytes.get(start..end)?;
    // The checksum, which is not read, has to be in the file.
    let next = end.checked_add(4).filter(|next| *next <= bytes.len())?;
    (length <= MAX_CHUNK && name.iter().all(u8::is_ascii_alphabetic)).then_some((name, data, next))
}

/// Whether `bytes` is a PNG the decoder may be given.
pub(crate) fn is_sound(bytes: &[u8]) -> bool {
    if !has(bytes, 0, &SIGNATURE) {
        return false;
    }
    let mut found = None;
    let (mut idat_bytes, mut palette, mut ended) = (0_u128, false, false);
    let mut pos = 8;
    while pos + 12 <= bytes.len() {
        let Some((name, data, next)) = chunk(bytes, pos) else {
            return false;
        };
        match (&found, name) {
            (None, b"IHDR") if data.len() == 13 => {
                let Some(read) = header(data) else {
                    return false;
                };
                found = Some(read);
            }
            (None, _) | (Some(_), b"IHDR") => return false,
            (Some(_), b"IDAT") => idat_bytes += u128::try_from(data.len()).unwrap_or(0),
            (Some(_), b"PLTE") => {
                if data.is_empty() || data.len() % 3 != 0 || data.len() > 768 {
                    return false;
                }
                palette = true;
            }
            (Some(_), b"IEND") => {
                ended = true;
                break;
            }
            _ => {}
        }
        pos = next;
    }
    let Some(header) = found else {
        return false;
    };
    // An empty IDAT, or none, is too little for any image.
    ended && (header.color_type != 3 || palette) && raw_length(&header) <= idat_bytes * MAX_RATIO
}

#[cfg(test)]
mod tests;
