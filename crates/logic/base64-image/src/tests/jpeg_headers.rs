//! Each raster format's header, read as a browser reads it.

use super::samples::*;
use super::*;

#[test]
fn a_jpeg_is_read_up_to_its_first_scan() {
    assert_eq!(size_of(&sample_jpeg(7, 5, 8, None)), Some((7, 5)));
    assert_eq!(size_of(&sample_jpeg(7, 5, 12, None)), Some((7, 5)));
    assert_eq!(size_of(&sample_jpeg(65500, 1, 8, None)), Some((65500, 1)));
    for (width, height, precision) in [
        (0, 5, 8),
        (5, 0, 8),
        (65501, 1, 8),
        (7, 5, 16),
        (7, 5, 4),
        (40000, 40000, 8),
        (23171, 23171, 8),
    ] {
        assert_eq!(
            size_of(&sample_jpeg(width, height, precision, None)),
            None,
            "{width}x{height} {precision}"
        );
    }
    let jpeg = sample_jpeg(7, 5, 8, None);
    for cut in 0..jpeg.len() {
        assert_eq!(
            size_of(&jpeg[..cut]).is_some(),
            cut == jpeg.len(),
            "cut at {cut}"
        );
    }
}

#[test]
fn a_jpeg_frame_is_checked_and_a_scan_before_it_is_not_loaded() {
    let jpeg = sample_jpeg(7, 5, 8, None);
    let at = |from: usize, value: u8| {
        let mut bytes = jpeg.clone();
        bytes[from] = value;
        size_of(&bytes)
    };
    for (marker, loads) in [
        (0xc0, true),
        (0xc1, true),
        (0xc2, true),
        (0xc3, true),
        (0xc5, false),
        (0xc6, false),
        (0xc7, false),
        (0xc9, true),
        (0xca, true),
        (0xcb, true),
        (0xcd, false),
        (0xce, false),
        (0xcf, false),
    ] {
        assert_eq!(at(3, marker).is_some(), loads, "{marker:x}");
    }
    assert_eq!(at(11, 0), None, "no components");
    assert_eq!(at(11, 4), None, "a length that does not fit");
    let scan = [vec![0xff, 0xd8], jpeg[jpeg.len() - 10..].to_vec()].concat();
    assert_eq!(size_of(&scan), None);
    let twice = [
        &jpeg[..jpeg.len() - 10],
        &jpeg[2..jpeg.len() - 10],
        &jpeg[jpeg.len() - 10..],
    ]
    .concat();
    assert_eq!(size_of(&twice), None, "two frames");
    let fill = [&jpeg[..2], &[0xff, 0xff][..], &jpeg[2..]].concat();
    assert_eq!(size_of(&fill), Some((7, 5)));
    let noise = [&jpeg[..2], &[0xff, 0xfe, 0, 2, 0x41, 0x42][..], &jpeg[2..]].concat();
    assert_eq!(size_of(&noise), Some((7, 5)));
    let restart = [&jpeg[..2], &[0xff, 0xd0, 0xff, 0x01][..], &jpeg[2..]].concat();
    assert_eq!(size_of(&restart), Some((7, 5)));
    for marker in [0xd8, 0xd9] {
        assert_eq!(
            size_of(&[&jpeg[..2], &[0xff, marker][..], &jpeg[2..]].concat()),
            None
        );
    }
    let short = [&jpeg[..2], &[0xff, 0xe0, 0, 1][..], &jpeg[2..]].concat();
    assert_eq!(size_of(&short), None, "a segment shorter than its length");
}

#[test]
fn an_exif_orientation_of_a_quarter_turn_swaps_the_sides_of_a_jpeg_and_a_png() {
    for big in [true, false] {
        for (orientation, turned) in [
            (0, false),
            (1, false),
            (4, false),
            (5, true),
            (6, true),
            (7, true),
            (8, true),
            (9, false),
        ] {
            let tiff = sample_tiff(big, orientation);
            let expected = if turned { (5, 7) } else { (7, 5) };
            assert_eq!(
                size_of(&sample_jpeg(7, 5, 8, Some(&tiff))),
                Some(expected),
                "{big} {orientation}"
            );
            let png = sample_png(7, 5);
            let with = [&png[..33], &sample_chunk("eXIf", &tiff), &png[33..]].concat();
            assert_eq!(size_of(&with), Some(expected), "png {big} {orientation}");
        }
    }
    let tiff = sample_tiff(true, 6);
    for bad in [
        &tiff[..3],
        &tiff[..9],
        &tiff[..19],
        b"XX\0*\0\0\0\x08".as_slice(),
        b"MM\0+\0\0\0\x08".as_slice(),
    ] {
        assert_eq!(size_of(&sample_jpeg(7, 5, 8, Some(bad))), Some((7, 5)));
    }
    // Only the first block is read, and a PNG's only before its data.
    let second = [sample_jpeg(7, 5, 8, Some(&sample_tiff(true, 1)))[..].to_vec()].concat();
    assert_eq!(size_of(&second), Some((7, 5)));
}
