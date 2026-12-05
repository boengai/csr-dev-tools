//! Each raster format's header, read as a browser reads it.

use super::samples::*;

#[test]
fn a_gif_is_the_larger_of_its_screen_and_its_first_image() {
    assert_eq!(size_of(&sample_gif((1, 1), [0, 0, 1, 1])), Some((1, 1)));
    assert_eq!(size_of(&sample_gif((0, 2), [0, 0, 1, 1])), Some((1, 2)));
    assert_eq!(size_of(&sample_gif((3, 0), [0, 0, 1, 1])), Some((3, 1)));
    assert_eq!(size_of(&sample_gif((1, 1), [2, 3, 5, 4])), Some((7, 7)));
    assert_eq!(size_of(&sample_gif((7, 9), [0, 0, 1, 1])), Some((7, 9)));
    assert_eq!(size_of(&sample_gif((65535, 65535), [0, 0, 1, 1])), None);
    assert_eq!(size_of(&sample_gif((0, 0), [0, 0, 0, 0])), None);
    let gif = sample_gif((1, 1), [0, 0, 1, 1]);
    for cut in 0..gif.len() {
        assert_eq!(
            size_of(&gif[..cut]).is_some(),
            cut == gif.len(),
            "cut at {cut}"
        );
    }
    let mut old = gif.clone();
    old[4] = b'7';
    assert_eq!(size_of(&old), Some((1, 1)));
    old[4] = b'8';
    assert_eq!(size_of(&old), None);
}

#[test]
fn a_gif_extension_is_skipped_and_a_trailer_before_an_image_is_no_image() {
    let gif = sample_gif((1, 1), [0, 0, 1, 1]);
    let comment = [
        &gif[..19],
        &[0x21, 0xfe, 3, b'a', b'b', b'c', 0][..],
        &gif[19..],
    ]
    .concat();
    assert_eq!(size_of(&comment), Some((1, 1)));
    let trailer = [&gif[..13], &[0x3b][..]].concat();
    assert_eq!(size_of(&trailer), None);
    let mut local = gif.clone();
    local[10] = 0;
    let bare = [&local[..13], &local[19..]].concat();
    assert_eq!(size_of(&bare), Some((1, 1)), "no colour table");
    let mut big = gif.clone();
    big[10] = 0x87;
    assert_eq!(size_of(&big), None, "a table that runs past the data");
}

#[test]
fn a_gif_colour_table_is_two_to_the_power_of_its_size_in_colours() {
    for bits in 0..=7_u8 {
        let mut bytes = b"GIF89a\x03\0\x02\0".to_vec();
        bytes.extend([0x80 | bits, 0, 0]);
        bytes.extend(vec![9; 3 * (2 << bits)]);
        bytes.extend([0x2c, 0, 0, 0, 0, 3, 0, 2, 0]);
        assert_eq!(size_of(&bytes), Some((3, 2)), "{bits}");
        // A table one byte short reads the image's descriptor as its end.
        let short = [&bytes[..13], &bytes[14..]].concat();
        assert_eq!(size_of(&short), None, "{bits} short");
    }
}

#[test]
fn a_gif_extension_must_be_whole() {
    let gif = sample_gif((1, 1), [0, 0, 1, 1]);
    // Cut at the extension's introducer and its label.
    assert_eq!(size_of(&gif[..20]), None);
    assert_eq!(size_of(&gif[..21]), None);
    let long = [&gif[..19], &[0x21, 0xfe, 200, 1, 2][..], &gif[19..]].concat();
    assert_eq!(size_of(&long), None, "a sub-block that runs on");
    let two = [&gif[..19], &[0x21, 0xfe, 1, 7, 2, 8, 9, 0][..], &gif[19..]].concat();
    assert_eq!(size_of(&two), Some((1, 1)), "two sub-blocks");
}
