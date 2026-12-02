/// Minimal PNG encoder for QR codes.

use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::Write;

/// Parse a hex color string like "#FF8800" or "#ff8800" into (R, G, B).
pub fn parse_hex_color(hex: &str) -> (u8, u8, u8) {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    (r, g, b)
}

/// CRC32 for PNG chunks (IEEE polynomial).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFFFFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFFFFFF
}

/// Standard base64 encoding.
pub fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();

    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);

        if chunk.len() > 1 {
            result.push(CHARS[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }

        if chunk.len() > 2 {
            result.push(CHARS[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }

    result
}

/// Encode QR modules as a PNG image.
/// Returns raw PNG bytes.
pub fn encode_png(
    modules: &[bool],
    qr_size: usize,
    pixel_size: usize,
    margin: usize,
    fg: (u8, u8, u8),
    bg: (u8, u8, u8),
) -> Vec<u8> {
    let margin_px = margin * pixel_size;
    let img_size = qr_size * pixel_size + 2 * margin_px;

    let mut png = Vec::new();

    // PNG signature
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    // IHDR chunk
    let mut ihdr_data = Vec::new();
    ihdr_data.extend_from_slice(b"IHDR");
    ihdr_data.extend_from_slice(&(img_size as u32).to_be_bytes()); // width
    ihdr_data.extend_from_slice(&(img_size as u32).to_be_bytes()); // height
    ihdr_data.push(8);  // bit depth
    ihdr_data.push(2);  // color type: RGB
    ihdr_data.push(0);  // compression
    ihdr_data.push(0);  // filter
    ihdr_data.push(0);  // interlace
    write_chunk(&mut png, &ihdr_data);

    // Build raw image data (filter byte 0 + RGB pixels per row)
    let mut raw = Vec::new();
    for y in 0..img_size {
        raw.push(0); // filter: None
        for x in 0..img_size {
            // Pixels inside the quiet zone are background. Test the pixel
            // coordinate against the margin first: `/` truncates toward zero,
            // so a pixel just left of / above the code (offset in
            // -(pixel_size - 1)..=-1) would otherwise map to module 0.
            let dark = x >= margin_px && y >= margin_px && {
                let qr_col = (x - margin_px) / pixel_size;
                let qr_row = (y - margin_px) / pixel_size;
                qr_row < qr_size && qr_col < qr_size && modules[qr_row * qr_size + qr_col]
            };
            let (r, g, b) = if dark { fg } else { bg };
            raw.push(r);
            raw.push(g);
            raw.push(b);
        }
    }

    // Compress with zlib
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&raw).unwrap();
    let compressed = encoder.finish().unwrap();

    // IDAT chunk
    let mut idat_data = Vec::new();
    idat_data.extend_from_slice(b"IDAT");
    idat_data.extend_from_slice(&compressed);
    write_chunk(&mut png, &idat_data);

    // IEND chunk
    let mut iend_data = Vec::new();
    iend_data.extend_from_slice(b"IEND");
    write_chunk(&mut png, &iend_data);

    png
}

/// Write a PNG chunk: length + type+data + CRC.
fn write_chunk(out: &mut Vec<u8>, type_and_data: &[u8]) {
    let data_len = (type_and_data.len() - 4) as u32;
    out.extend_from_slice(&data_len.to_be_bytes());
    out.extend_from_slice(type_and_data);
    let crc = crc32(type_and_data);
    out.extend_from_slice(&crc.to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_black() {
        assert_eq!(parse_hex_color("#000000"), (0, 0, 0));
    }

    #[test]
    fn parse_white() {
        assert_eq!(parse_hex_color("#ffffff"), (255, 255, 255));
    }

    #[test]
    fn parse_orange() {
        assert_eq!(parse_hex_color("#FF8800"), (255, 136, 0));
    }

    #[test]
    fn png_starts_with_signature() {
        let modules = vec![true, false, false, true];
        let png = encode_png(&modules, 2, 1, 0, (0, 0, 0), (255, 255, 255));
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    /// Decode an RGB, 8-bit, filter-0 PNG as produced by `encode_png` into
    /// (side, rows of RGB pixels).
    fn decode_png(png: &[u8]) -> (usize, Vec<Vec<(u8, u8, u8)>>) {
        use flate2::read::ZlibDecoder;
        use std::io::Read;

        let width = u32::from_be_bytes(png[16..20].try_into().unwrap()) as usize;
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap()) as usize;
        assert_eq!(width, height, "QR images are square");

        // Single IDAT chunk follows the 25-byte signature + IHDR.
        let idat_len = u32::from_be_bytes(png[33..37].try_into().unwrap()) as usize;
        assert_eq!(&png[37..41], b"IDAT");
        let mut raw = Vec::new();
        ZlibDecoder::new(&png[41..41 + idat_len])
            .read_to_end(&mut raw)
            .unwrap();

        let stride = 1 + width * 3;
        assert_eq!(raw.len(), stride * height);
        let rows = (0..height)
            .map(|y| {
                assert_eq!(raw[y * stride], 0, "filter byte");
                (0..width)
                    .map(|x| {
                        let i = y * stride + 1 + x * 3;
                        (raw[i], raw[i + 1], raw[i + 2])
                    })
                    .collect()
            })
            .collect();
        (width, rows)
    }

    #[test]
    fn png_quiet_zone_is_exactly_margin_times_pixel_size_at_every_scale() {
        // Every module dark, so any non-background pixel is a module pixel.
        let fg = (0, 0, 0);
        let bg = (255, 255, 255);
        let qr_size = 3;
        let margin = 2;
        let modules = vec![true; qr_size * qr_size];

        for pixel_size in 1..=6 {
            let png = encode_png(&modules, qr_size, pixel_size, margin, fg, bg);
            let (side, rows) = decode_png(&png);
            let border = margin * pixel_size;
            let code = qr_size * pixel_size;
            assert_eq!(side, code + 2 * border, "image side at {pixel_size}px");

            let is_fg = |x: usize, y: usize| rows[y][x] == fg;
            for i in 0..side {
                // Each of the four edges, scanned across the full image.
                let in_code = (border..border + code).contains(&i);
                for edge in [0, border - 1, side - border, side - 1] {
                    // Rows/columns in the quiet zone are all background.
                    assert!(
                        !is_fg(i, edge),
                        "top/bottom border ({i},{edge}) at {pixel_size}px"
                    );
                    assert!(
                        !is_fg(edge, i),
                        "left/right border ({edge},{i}) at {pixel_size}px"
                    );
                }
                // The code area starts exactly at `border` and ends at `border + code`.
                assert_eq!(
                    is_fg(i, side / 2),
                    in_code,
                    "x={i} on the middle row at {pixel_size}px"
                );
                assert_eq!(
                    is_fg(side / 2, i),
                    in_code,
                    "y={i} on the middle column at {pixel_size}px"
                );
            }
        }
    }

    #[test]
    fn png_border_pixel_widths_at_4px_per_module() {
        // The issue's case: 4 px/module, 2-module margin -> borders are 8 px, not 5.
        let (fg, bg) = ((0, 0, 0), (255, 255, 255));
        let png = encode_png(&vec![true; 4], 2, 4, 2, fg, bg);
        let (side, rows) = decode_png(&png);
        assert_eq!(side, 24);
        let first_fg_x = rows[12].iter().position(|&p| p == fg).unwrap();
        let last_fg_x = rows[12].iter().rposition(|&p| p == fg).unwrap();
        let first_fg_y = (0..side).position(|y| rows[y][12] == fg).unwrap();
        assert_eq!(first_fg_x, 8, "left border");
        assert_eq!(side - 1 - last_fg_x, 8, "right border");
        assert_eq!(first_fg_y, 8, "top border");
    }

    #[test]
    fn base64_encodes_correctly() {
        assert_eq!(base64_encode(b"Hello"), "SGVsbG8=");
        assert_eq!(base64_encode(b"Man"), "TWFu");
    }
}
