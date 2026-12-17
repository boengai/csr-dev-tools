//! A minimal PNG encoder for QR codes.

use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

type Rgb = (u8, u8, u8);

/// Parse a hex color string like "#FF8800" or "#ff8800" into (R, G, B).
///
/// `None` when the text after any `#`s has no three byte pairs to read: it is
/// under six bytes long, or a pair would cut a character in two. A pair that
/// can be read but is not hexadecimal counts as 0.
pub(crate) fn parse_hex_color(hex: &str) -> Option<Rgb> {
    let hex = hex.trim_start_matches('#');
    let channel = |start: usize| {
        hex.get(start..start + 2)
            .map(|pair| u8::from_str_radix(pair, 16).unwrap_or(0))
    };
    Some((channel(0)?, channel(2)?, channel(4)?))
}

/// CRC32 for PNG chunks (IEEE polynomial).
fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

/// Standard base64 encoding.
pub(crate) fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();

    for chunk in data.chunks(3) {
        // The chunk's bytes, high end first, in the low 24 bits.
        let mut bytes = [0; 4];
        bytes[1..=chunk.len()].copy_from_slice(chunk);
        let triple = u32::from_be_bytes(bytes);

        // n bytes fill n + 1 characters; `=` fills the rest of the four.
        for (position, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if position <= chunk.len() {
                result.push(char::from(CHARS[((triple >> shift) & 0x3F) as usize]));
            } else {
                result.push('=');
            }
        }
    }

    result
}

/// Encode QR modules as a PNG image.
/// Returns raw PNG bytes, or `None` if a size does not fit its PNG field or
/// zlib fails. Neither happens for the sizes `module_pixel_size` gives.
pub(crate) fn encode_png(
    modules: &[bool],
    qr_size: usize,
    pixel_size: usize,
    margin: usize,
    fg: Rgb,
    bg: Rgb,
) -> Option<Vec<u8>> {
    let img_size = (qr_size + 2 * margin) * pixel_size;
    let side = u32::try_from(img_size).ok()?.to_be_bytes();

    // PNG signature
    let mut png = vec![137, 80, 78, 71, 13, 10, 26, 10];

    // Width, height, then: bit depth 8, color type RGB, and the only
    // compression and filter methods, without interlacing.
    let mut header = [side, side].concat();
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(&mut png, *b"IHDR", &header)?;

    // Build raw image data (filter byte 0 + RGB pixels per row)
    let module = |pixel| module_at(pixel, pixel_size, margin, qr_size);
    let mut raw = Vec::new();
    for y in 0..img_size {
        raw.push(0); // filter: None
        let row = module(y);
        for x in 0..img_size {
            let dark = matches!(
                (row, module(x)),
                (Some(row), Some(col)) if modules[row * qr_size + col]
            );
            raw.extend(<[u8; 3]>::from(if dark { fg } else { bg }));
        }
    }

    // Compress with zlib
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&raw).ok()?;
    write_chunk(&mut png, *b"IDAT", &encoder.finish().ok()?)?;

    write_chunk(&mut png, *b"IEND", &[])?;

    Some(png)
}

/// The module under a pixel, along one axis; `None` is the quiet zone.
fn module_at(pixel: usize, pixel_size: usize, margin: usize, qr_size: usize) -> Option<usize> {
    let module = pixel.checked_sub(margin * pixel_size)? / pixel_size;
    (module < qr_size).then_some(module)
}

/// Write a PNG chunk: length + type + data + CRC.
fn write_chunk(out: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) -> Option<()> {
    let length = u32::try_from(data.len()).ok()?;
    out.extend_from_slice(&length.to_be_bytes());
    let start = out.len();
    out.extend_from_slice(&kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
    Some(())
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use flate2::read::ZlibDecoder;

    use super::*;

    #[test]
    fn parse_black() {
        assert_eq!(parse_hex_color("#000000"), Some((0, 0, 0)));
    }

    #[test]
    fn parse_white() {
        assert_eq!(parse_hex_color("#ffffff"), Some((255, 255, 255)));
    }

    #[test]
    fn parse_orange() {
        assert_eq!(parse_hex_color("#FF8800"), Some((255, 136, 0)));
    }

    #[test]
    fn a_pair_that_is_not_hexadecimal_reads_as_zero() {
        assert_eq!(parse_hex_color("zz80zz"), Some((0, 128, 0)));
        assert_eq!(parse_hex_color("orange"), Some((0, 0, 0)));
    }

    #[test]
    fn only_the_first_three_pairs_are_read() {
        assert_eq!(parse_hex_color("##12345678"), Some((0x12, 0x34, 0x56)));
        assert_eq!(parse_hex_color("123456€"), Some((0x12, 0x34, 0x56)));
    }

    #[test]
    fn a_color_without_three_pairs_is_refused() {
        // Too short, or a pair would cut a character in two.
        for color in ["", "#", "f", "#fff", "#fffff", "abc€45", "€€€", "🎉🎉"] {
            assert_eq!(parse_hex_color(color), None, "{color:?}");
        }
    }

    #[test]
    fn crc32_matches_its_check_values() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }

    #[test]
    fn base64_encodes_correctly() {
        assert_eq!(base64_encode(b"Hello"), "SGVsbG8=");
        assert_eq!(base64_encode(b"Man"), "TWFu");
    }

    #[test]
    fn base64_matches_the_rfc_4648_vectors() {
        for (input, output) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64_encode(input.as_bytes()), output);
        }
        // The end of the alphabet.
        assert_eq!(base64_encode(&[0xFB, 0xEF, 0xFF]), "++//");
    }

    #[test]
    fn png_starts_with_signature() {
        let modules = vec![true, false, false, true];
        let png = encode_png(&modules, 2, 1, 0, (0, 0, 0), (255, 255, 255)).unwrap();
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    /// Each chunk's type and data, after checking its length and CRC.
    fn chunks(png: &[u8]) -> Vec<(&[u8], &[u8])> {
        let mut rest = &png[8..];
        let mut chunks = Vec::new();
        while !rest.is_empty() {
            let length = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
            let (chunk, after) = rest[4..].split_at(4 + length);
            assert_eq!(after[..4], crc32(chunk).to_be_bytes());
            chunks.push(chunk.split_at(4));
            rest = &after[4..];
        }
        chunks
    }

    #[test]
    fn a_png_holds_a_header_the_pixels_and_an_end() {
        let fg = (1, 2, 3);
        let bg = (250, 251, 252);
        let modules = [true, false, false, true];
        let png = encode_png(&modules, 2, 3, 1, fg, bg).unwrap();

        let chunks = chunks(&png);
        let kinds: Vec<&[u8]> = chunks.iter().map(|chunk| chunk.0).collect();
        assert_eq!(kinds, [b"IHDR", b"IDAT", b"IEND"]);
        assert_eq!(chunks[0].1, [0, 0, 0, 12, 0, 0, 0, 12, 8, 2, 0, 0, 0]);
        assert_eq!(chunks[2].1, [0u8; 0]);

        let mut raw = Vec::new();
        ZlibDecoder::new(chunks[1].1).read_to_end(&mut raw).unwrap();
        // Two modules of 3 px inside a 3 px margin.
        let drawing = [
            "............",
            "............",
            "............",
            "...###......",
            "...###......",
            "...###......",
            "......###...",
            "......###...",
            "......###...",
            "............",
            "............",
            "............",
        ];
        let expected: Vec<u8> = drawing
            .iter()
            .flat_map(|row| {
                let pixels = row
                    .chars()
                    .flat_map(|pixel| <[u8; 3]>::from(if pixel == '#' { fg } else { bg }));
                std::iter::once(0).chain(pixels)
            })
            .collect();
        assert_eq!(raw, expected);
    }

    /// The pixels `encode_png` wrote, one `Vec` per row.
    fn pixels(png: &[u8], side: usize) -> Vec<Vec<[u8; 3]>> {
        let chunks = chunks(png);
        let mut raw = Vec::new();
        ZlibDecoder::new(chunks[1].1).read_to_end(&mut raw).unwrap();
        raw.chunks(1 + side * 3)
            .map(|row| row[1..].chunks(3).map(|p| [p[0], p[1], p[2]]).collect())
            .collect()
    }

    #[test]
    fn the_quiet_zone_is_the_margin_times_the_module_size_at_every_scale() {
        let (fg, bg) = ((0, 0, 0), (255, 255, 255));
        for pixel_size in 1..=6 {
            let png = encode_png(&[true; 9], 3, pixel_size, 2, fg, bg).unwrap();
            let side = (3 + 2 * 2) * pixel_size;
            let rows = pixels(&png, side);
            let (border, code) = (2 * pixel_size, 3 * pixel_size);
            for i in 0..side {
                let in_code = (border..border + code).contains(&i);
                // Along the middle row and column the code starts and ends
                // exactly where the quiet zone does.
                assert_eq!(
                    rows[side / 2][i] == [0, 0, 0],
                    in_code,
                    "x {i}, {pixel_size}px"
                );
                assert_eq!(
                    rows[i][side / 2] == [0, 0, 0],
                    in_code,
                    "y {i}, {pixel_size}px"
                );
            }
        }
    }

    #[test]
    fn four_pixel_modules_leave_a_border_of_eight() {
        let png = encode_png(&[true; 4], 2, 4, 2, (0, 0, 0), (255, 255, 255)).unwrap();
        let rows = pixels(&png, 24);
        assert_eq!(rows[12].iter().position(|p| *p == [0, 0, 0]), Some(8));
        assert_eq!(rows[12].iter().rposition(|p| *p == [0, 0, 0]), Some(15));
        assert_eq!(rows.iter().position(|row| row[12] == [0, 0, 0]), Some(8));
    }

    #[test]
    fn module_at_maps_a_pixel_to_its_module() {
        let along = |pixel_size, margin| {
            (0..12)
                .map(|pixel| module_at(pixel, pixel_size, margin, 2))
                .collect::<Vec<_>>()
        };
        let (a, b, q) = (Some(0), Some(1), None);
        assert_eq!(along(3, 1), [q, q, q, a, a, a, b, b, b, q, q, q]);
        assert_eq!(along(1, 2), [q, q, a, b, q, q, q, q, q, q, q, q]);
        assert_eq!(along(4, 0), [a, a, a, a, b, b, b, b, q, q, q, q]);
    }
}
