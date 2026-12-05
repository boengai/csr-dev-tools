//! The logic of Base64 to Image: `main`'s `detectFormatFromBase64` cases, the
//! text and the caption, each format's header, and input that must fail closed.
//! The browser's own answers, over a corpus, are in `tests/javascript.rs`.

use logic_image_base64::encode;

use super::*;

/// A PNG of `width` by `height`: header, one chunk of data, end.
pub(crate) fn sample_png(width: u32, height: u32) -> Vec<u8> {
    let mut header = [0_u8; 13];
    header[..4].copy_from_slice(&width.to_be_bytes());
    header[4..8].copy_from_slice(&height.to_be_bytes());
    header[8] = 8;
    let mut bytes = png::SIGNATURE.to_vec();
    bytes.extend(sample_chunk("IHDR", &header));
    bytes.extend(sample_chunk("IDAT", &[0x78, 0x9c, 0x63, 0x00, 0x00]));
    bytes.extend(sample_chunk("IEND", &[]));
    bytes
}

pub(crate) fn sample_chunk(name: &str, data: &[u8]) -> Vec<u8> {
    let mut chunk = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    chunk.extend(name.as_bytes());
    chunk.extend(data);
    chunk.extend(png::crc32(&chunk[4..]).to_be_bytes());
    chunk
}

/// The text of a data URI of `bytes`, typed `mime`.
pub(crate) fn sample_uri(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", encode(bytes))
}

fn info_of(text: &str) -> Base64Image {
    base64_to_image_info(text).unwrap()
}

mod bmp_headers;
mod caption;
mod data_uri;
mod format;
mod gif_headers;
mod hostile;
mod jpeg_headers;
mod markup;
mod png_headers;
mod samples;
mod svg_sizes;
mod webp_headers;
