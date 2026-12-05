//! Each raster format's header, read as a browser reads it.

use super::samples::*;
use super::*;

#[test]
fn a_png_is_read_from_its_header() {
    assert_eq!(size_of(&sample_png(3, 2)), Some((3, 2)));
    assert_eq!(size_of(&sample_png(1_000_000, 1)), Some((1_000_000, 1)));
    assert_eq!(size_of(&sample_png(23170, 23170)), Some((23170, 23170)));
}

#[test]
fn a_png_the_browser_refuses_is_refused() {
    for (width, height) in [
        (0, 5),
        (5, 0),
        (1_000_001, 1),
        (23171, 23171),
        (u32::MAX, u32::MAX),
        (0x8000_0000, 1),
    ] {
        assert_eq!(
            size_of(&sample_png(width, height)),
            None,
            "{width}x{height}"
        );
    }
    let mut broken = sample_png(3, 2);
    broken[29] ^= 1;
    assert_eq!(size_of(&broken), None, "a checksum");
    let whole = sample_png(3, 2);
    let (head, data) = (whole[..33].to_vec(), whole[33..].to_vec());
    assert_eq!(
        size_of(&[&head[..], &sample_chunk("tEXt", b"a\0b"), &data].concat()),
        Some((3, 2))
    );
    assert_eq!(
        size_of(&[&head[..], &sample_chunk("IEND", &[])].concat()),
        None,
        "no data"
    );
    assert_eq!(size_of(&head), None, "no chunk after the header");
    assert_eq!(
        size_of(&[&head[..], &[0xff; 8]].concat()),
        None,
        "a chunk that is not whole"
    );
    assert_eq!(
        size_of(&[&head[..], &data[..6]].concat()),
        None,
        "a chunk header cut short"
    );
    assert_eq!(size_of(&[&head[..], &data[..8]].concat()), Some((3, 2)));
}

#[test]
fn each_header_field_of_a_png_is_checked() {
    let with = |at: usize, value: u8| {
        let mut bytes = sample_png(3, 2);
        bytes[at] = value;
        // The checksum is made again, for the field alone to be what is wrong.
        let sum = png::crc32(&bytes[12..29]).to_be_bytes();
        bytes[29..33].copy_from_slice(&sum);
        size_of(&bytes)
    };
    for (colour, depths) in [
        (0, vec![1, 2, 4, 8, 16]),
        (2, vec![8, 16]),
        (3, vec![1, 2, 4, 8]),
        (4, vec![8, 16]),
        (6, vec![8, 16]),
    ] {
        for depth in 0..=17 {
            let mut bytes = sample_png(3, 2);
            bytes[24] = depth;
            bytes[25] = colour;
            let sum = png::crc32(&bytes[12..29]).to_be_bytes();
            bytes[29..33].copy_from_slice(&sum);
            assert_eq!(
                size_of(&bytes).is_some(),
                depths.contains(&depth),
                "colour {colour} depth {depth}"
            );
        }
    }
    assert_eq!(with(25, 1), None, "colour type 1");
    assert_eq!(with(25, 7), None);
    assert_eq!(with(26, 1), None, "compression");
    assert_eq!(with(27, 1), None, "filter");
    assert_eq!(with(28, 1), Some((3, 2)), "interlace");
    assert_eq!(with(28, 2), None);
}

#[test]
fn bytes_that_are_no_known_image_are_not_one() {
    for bytes in [
        &b""[..],
        b"hello world",
        b"\0\0\0\0",
        b"BM",
        b"RIFF",
        b"GIF",
        b"\xff\xd8",
        b"\x89PNG",
    ] {
        assert_eq!(size_of(bytes), None, "{bytes:?}");
        assert_eq!(dimensions(bytes, true), None);
    }
}
