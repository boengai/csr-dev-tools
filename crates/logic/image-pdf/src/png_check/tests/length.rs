//! How long the data of a header has to be, and the bound on what a stream can fill.

use super::*;
use crate::tests::fixtures::{PNG_SIGNATURE, PngSpec, cat, chunk, ihdr, zlib};

#[test]
fn the_raw_length_counts_a_filter_byte_and_the_packed_pixels_of_each_row() {
    let raw = |width, height, depth, color_type, interlace| {
        raw_length(&header_of(width, height, depth, color_type, interlace).unwrap())
    };
    assert_eq!(raw(7, 5, 8, 2, 0), (7 * 3 + 1) * 5);
    assert_eq!(
        raw(9, 2, 1, 0, 0),
        (1 + 2) * 2,
        "nine one-bit pixels take two bytes"
    );
    assert_eq!(raw(8, 2, 1, 0, 0), (1 + 1) * 2);
    assert_eq!(raw(3, 4, 4, 3, 0), (1 + 2) * 4);
    assert_eq!(raw(3, 1, 16, 6, 0), 1 + 3 * 8);
    assert_eq!(raw(5, 1, 8, 4, 0), 1 + 5 * 2);
}

#[test]
fn an_interlaced_image_takes_its_seven_passes() {
    let raw = |width, height| raw_length(&header_of(width, height, 8, 2, 1).unwrap());
    // 3 by 3: passes of 1x1, 0, 0, 1x1, 2x1, 1x2 and 3x1 pixels, a filter byte to each of the 6 rows.
    assert_eq!(raw(3, 3), 27 + 6);
    assert_eq!(raw(1, 1), 4);
    // 2 by 2: 1x1, 0, 0, 0, 0, 1x1 and 2x1.
    assert_eq!(raw(2, 2), 4 + 4 + 7);
    // 8 by 8 has every pass: 1x1, 1x1, 2x1, 2x2, 4x2, 4x4 and 8x4.
    let passes = [(1, 1), (1, 1), (2, 1), (2, 2), (4, 2), (4, 4), (8, 4)];
    let expected: u128 = passes.iter().map(|&(w, h)| (1 + 3 * w) * h).sum();
    assert_eq!(raw(8, 8), expected);
    // A pass that is empty adds nothing, not a row of filter bytes.
    assert_eq!(raw(1, 8), 32);
    assert_eq!(raw(8, 1), 28);
}

#[test]
fn no_deflate_stream_fills_a_header_by_more_than_1032_to_one() {
    // Rows of one grey pixel take 2 bytes each: 2 IDAT bytes can fill 1032 of them, and no more.
    let grey = |height: u32, idat: &[u8]| {
        PngSpec {
            color_type: 0,
            idat: Some(idat.to_vec()),
            ..spec(1, height)
        }
        .build()
    };
    assert!(is_sound(&grey(1032, &[1, 2])));
    assert!(!is_sound(&grey(1033, &[1, 2])));
    assert!(is_sound(&grey(1548, &[1, 2, 3])));
    assert!(!is_sound(&grey(1549, &[1, 2, 3])));
    // The bytes of every IDAT count.
    let split = cat(&[
        &PNG_SIGNATURE,
        &ihdr(1, 1032, 8, 0, 0),
        &chunk("IDAT", &[1]),
        &chunk("IDAT", &[2]),
        &chunk("IEND", &[]),
    ]);
    assert!(is_sound(&split));
    let too_tall = cat(&[
        &PNG_SIGNATURE,
        &ihdr(1, 1033, 8, 0, 0),
        &chunk("IDAT", &[1]),
        &chunk("IDAT", &[2]),
        &chunk("IEND", &[]),
    ]);
    assert!(!is_sound(&too_tall));
    assert!(!is_sound(&with_idat(30_000, 30_000, &zlib(&[0; 100]))));
    // No data at all.
    assert!(!is_sound(&grey(1, &[])));
}
