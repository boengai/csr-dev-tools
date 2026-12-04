//! Each raster format's header, read as a browser reads it.

use super::*;

pub(super) fn size_of(bytes: &[u8]) -> Option<(u32, u32)> {
    dimensions(bytes, false)
}

pub(super) fn sample_gif(screen: (u16, u16), frame: [u16; 4]) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend(screen.0.to_le_bytes());
    bytes.extend(screen.1.to_le_bytes());
    bytes.extend([0x80, 0, 0, 255, 255, 255, 0, 0, 0]);
    bytes.extend([0x21, 0xf9, 4, 0, 0, 0, 0, 0, 0x2c]);
    for value in frame {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

pub(super) fn sample_bmp(width: i32, height: i32, bits: u16, compression: u32) -> Vec<u8> {
    let mut bytes = b"BM".to_vec();
    bytes.resize(14, 0);
    bytes.extend(40_u32.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(bits.to_le_bytes());
    bytes.extend(compression.to_le_bytes());
    bytes.resize(54, 0);
    bytes.resize(54 + 1100, 0);
    bytes
}

pub(super) fn sample_jpeg(width: u16, height: u16, precision: u8, exif: Option<&[u8]>) -> Vec<u8> {
    let mut bytes = vec![0xff, 0xd8];
    if let Some(tiff) = exif {
        let body = [b"Exif\0\0".as_slice(), tiff].concat();
        bytes.extend([0xff, 0xe1]);
        bytes.extend(u16::try_from(body.len() + 2).unwrap().to_be_bytes());
        bytes.extend(body);
    }
    bytes.extend([0xff, 0xc0, 0, 11, precision]);
    bytes.extend(height.to_be_bytes());
    bytes.extend(width.to_be_bytes());
    bytes.extend([1, 1, 0x11, 0]);
    bytes.extend([0xff, 0xda, 0, 8, 1, 1, 0, 0, 0x3f, 0]);
    bytes
}

pub(super) fn sample_tiff(big: bool, orientation: u16) -> Vec<u8> {
    let short = |value: u16| {
        if big {
            value.to_be_bytes()
        } else {
            value.to_le_bytes()
        }
    };
    let long = |value: u32| {
        if big {
            value.to_be_bytes()
        } else {
            value.to_le_bytes()
        }
    };
    let order: &[u8] = if big { b"MM" } else { b"II" };
    [
        order,
        &short(42),
        &long(8),
        &short(1),
        &short(0x112),
        &short(3),
        &long(1),
        &short(orientation),
        &[0, 0],
        &long(0),
    ]
    .concat()
}

pub(super) fn sample_webp(chunks: &[u8]) -> Vec<u8> {
    let mut bytes = b"RIFF".to_vec();
    bytes.extend(u32::try_from(chunks.len() + 4).unwrap().to_le_bytes());
    bytes.extend(b"WEBP");
    bytes.extend(chunks);
    bytes
}

pub(super) fn lossless_chunk(width: u32, height: u32) -> Vec<u8> {
    let mut chunk = b"VP8L".to_vec();
    chunk.extend(10_u32.to_le_bytes());
    chunk.push(0x2f);
    chunk.extend(((width - 1) | ((height - 1) << 14)).to_le_bytes());
    chunk.resize(18, 0);
    chunk
}

pub(super) fn extended_chunk(width: u32, height: u32) -> Vec<u8> {
    let mut chunk = b"VP8X".to_vec();
    chunk.extend(10_u32.to_le_bytes());
    chunk.extend([0, 0, 0, 0]);
    chunk.extend(&(width - 1).to_le_bytes()[..3]);
    chunk.extend(&(height - 1).to_le_bytes()[..3]);
    chunk
}

/// A JPEG with an EXIF block, for the tests that change its bytes.
pub(super) fn jpeg_with_exif() -> Vec<u8> {
    sample_jpeg(7, 5, 8, Some(&sample_tiff(true, 6)))
}
