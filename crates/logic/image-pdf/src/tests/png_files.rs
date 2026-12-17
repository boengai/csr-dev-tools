//! PNG files the reader has to leave out, each judged on its own: `main`'s
//! `readPng` and `pngDataInflates` cases. A broken PNG is left out of the PDF
//! and the others still convert, where it used to fail the whole PDF.

use super::fixtures::{
    PNG_SIGNATURE, PngSpec, cat, chunk, ihdr, noise, png, scanlines, u32be, zlib,
};
use super::shim::add;
use crate::Added;
use crate::{Kind, Layout, Pdf, Rotation};

/// Whether the PDF took the file. An error would be the whole PDF failing.
fn takes(bytes: Vec<u8>) -> bool {
    let mut pdf = Pdf::new(Layout::OnePerPage);
    add(&mut pdf, Kind::Png, bytes, Rotation::None) == Added::Yes
}

fn idat_of(png: &[u8]) -> Vec<u8> {
    let at = png.windows(4).position(|w| w == b"IDAT").unwrap();
    let length = u32::from_be_bytes(png[at - 4..at].try_into().unwrap()) as usize;
    png[at + 4..at + 4 + length].to_vec()
}

fn with_idat(width: u32, height: u32, idat: Vec<u8>) -> Vec<u8> {
    PngSpec {
        idat: Some(idat),
        ..PngSpec::new(width, height)
    }
    .build()
}

#[test]
fn a_sound_png_is_taken() {
    assert!(takes(png(7, 5)));
    assert!(takes(cat(&[&png(4, 4), &[1, 2, 3]])), "bytes after IEND");
}

#[test]
fn a_palette_png_is_taken_with_its_palette_and_not_without() {
    let palette = chunk("PLTE", &[0, 0, 0, 255, 255, 255]);
    let indexed = |after: Vec<Vec<u8>>| PngSpec {
        color_type: 3,
        after,
        idat: Some(zlib(&scanlines(2, 2, 1, |x, _, _| {
            u8::try_from(x % 2).unwrap()
        }))),
        ..PngSpec::new(2, 2)
    };
    assert!(takes(indexed(vec![palette]).build()));
    assert!(!takes(indexed(vec![]).build()));
}

#[test]
fn several_idat_chunks_make_one_stream() {
    let whole = idat_of(&png(30, 20));
    let (first, second) = whole.split_at(40);
    let split = cat(&[
        &PNG_SIGNATURE,
        &ihdr(30, 20, 8, 2, 0),
        &chunk("IDAT", first),
        &chunk("IDAT", second),
        &chunk("IEND", &[]),
    ]);
    assert!(takes(split));
}

#[test]
fn an_interlaced_png_is_taken_by_the_size_of_its_seven_passes() {
    // 3 by 3: passes of 1 by 1, none, none, 1 by 1, 2 by 1, 1 by 2 and 3 by 1
    // pixels, a filter byte to each of the 6 rows.
    let raw = vec![0; 27 + 6];
    let interlaced = PngSpec {
        interlace: 1,
        idat: Some(zlib(&raw)),
        ..PngSpec::new(3, 3)
    };
    assert!(takes(interlaced.build()));
    let short = PngSpec {
        idat: Some(zlib(&raw[..raw.len() - 1])),
        ..interlaced
    };
    assert!(!takes(short.build()));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table of the files that are not pictures"
)]
fn what_is_not_a_png_is_left_out() {
    let whole = png(100, 100);
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", vec![]),
        ("text", b"not really a png".to_vec()),
        ("the first 200 bytes of a PNG", whole[..200].to_vec()),
        ("the signature alone", PNG_SIGNATURE.to_vec()),
        (
            "a bad signature",
            cat(&[&[0x89, 0x50, 0x4E, 0x47, 0, 0, 0, 0], &whole[8..]]),
        ),
        (
            "no IDAT",
            cat(&[&PNG_SIGNATURE, &ihdr(4, 4, 8, 2, 0), &chunk("IEND", &[])]),
        ),
        (
            "no IHDR first",
            cat(&[
                &PNG_SIGNATURE,
                &chunk("IDAT", &[1, 2, 3]),
                &ihdr(4, 4, 8, 2, 0),
                &chunk("IEND", &[]),
            ]),
        ),
        (
            "an IHDR of the wrong length",
            cat(&[
                &PNG_SIGNATURE,
                &chunk("IHDR", &[0, 0, 0, 1]),
                &chunk("IDAT", &[1]),
                &chunk("IEND", &[]),
            ]),
        ),
        (
            "a second IHDR",
            PngSpec {
                after: vec![ihdr(4, 4, 8, 2, 0)],
                ..PngSpec::new(4, 4)
            }
            .build(),
        ),
        ("a zero width", PngSpec::new(0, 4).build()),
        ("a zero height", PngSpec::new(4, 0).build()),
        (
            "a colour type PNG does not define",
            PngSpec {
                color_type: 1,
                ..PngSpec::new(4, 4)
            }
            .build(),
        ),
        (
            "a depth the colour type does not allow",
            PngSpec {
                depth: 4,
                ..PngSpec::new(4, 4)
            }
            .build(),
        ),
        (
            "an unknown interlace method",
            PngSpec {
                interlace: 2,
                ..PngSpec::new(4, 4)
            }
            .build(),
        ),
        (
            "a chunk longer than the file",
            cat(&[
                &PNG_SIGNATURE,
                &ihdr(4, 4, 8, 2, 0),
                &u32be(1_000_000),
                b"IDAT",
                &[1, 2, 3],
            ]),
        ),
        (
            "a chunk length of 2^32 - 1",
            cat(&[
                &PNG_SIGNATURE,
                &ihdr(4, 4, 8, 2, 0),
                &u32be(u32::MAX),
                b"IDAT",
                &[1, 2, 3],
            ]),
        ),
        (
            "a chunk type that is not letters",
            cat(&[
                &PNG_SIGNATURE,
                &ihdr(4, 4, 8, 2, 0),
                &chunk("ID\u{1}T", &[1]),
                &chunk("IEND", &[]),
            ]),
        ),
    ];
    for (label, bytes) in cases {
        assert!(!takes(bytes), "{label}");
    }
}

#[test]
fn a_png_with_no_end_is_left_out() {
    let spec = PngSpec {
        with_iend: false,
        ..PngSpec::new(4, 4)
    };
    assert!(!takes(spec.build()));
}

#[test]
fn a_header_that_no_deflate_stream_could_fill_is_left_out() {
    // 30000 by 30000 pixels from 100 bytes of zeros: past 1032 to 1.
    assert!(!takes(with_idat(30_000, 30_000, zlib(&[0; 100]))));
    // Small enough to be held, and as empty.
    assert!(!takes(with_idat(9_000, 9_000, zlib(&[0; 100]))));
}

#[test]
fn a_stream_that_stops_before_the_image_ends_is_left_out() {
    let stream = idat_of(&png(30, 20));
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("cut at its midpoint", stream[..stream.len() / 2].to_vec()),
        ("cut in the zlib header", stream[..3].to_vec()),
        ("of zero bytes", vec![0; 300]),
        (
            "of unrelated bytes",
            (0..300_u32)
                .map(|i| u8::try_from((i * 37 + 11) % 256).unwrap())
                .collect(),
        ),
        (
            "an open stored block with no data",
            vec![0x78, 0x01, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0, 0],
        ),
        (
            "of less than the image needs",
            zlib(&scanlines(30, 10, 3, noise)),
        ),
    ];
    for (label, idat) in cases {
        assert!(!takes(with_idat(30, 20, idat)), "{label}");
    }
}

#[test]
fn a_stream_without_its_checksum_is_taken_for_the_decoder_does_not_check_it() {
    // A known difference from the React Tool: the decoder here skips the
    // Adler-32, so the image is whole and is kept rather than left out.
    let stream = idat_of(&png(30, 20));
    assert!(takes(with_idat(
        30,
        20,
        stream[..stream.len() - 4].to_vec()
    )));
}

#[test]
fn a_stream_made_for_a_larger_image_does_not_make_this_one_wrong() {
    // The data a 30 by 40 image holds, behind the header of a 30 by 20 one.
    let more = zlib(&scanlines(30, 40, 3, noise));
    let taken = takes(with_idat(30, 20, more));
    // Where the decoder reads only what the header says, the picture is whole.
    assert!(taken);
}

#[test]
fn a_long_chunk_walk_takes_no_time_to_speak_of() {
    let filler: Vec<Vec<u8>> = (0..20_000).map(|_| chunk("tEXt", &[65, 0, 66])).collect();
    let spec = PngSpec {
        after: filler,
        ..PngSpec::new(4, 4)
    };
    assert!(takes(spec.build()));
}

#[test]
fn a_broken_png_does_not_stop_the_others() {
    let mut pdf = Pdf::new(Layout::OnePerPage);
    let broken = png(300, 300)[..200].to_vec();
    for (bytes, expected) in [
        (png(30, 30), Added::Yes),
        (broken, Added::Skipped),
        (png(20, 20), Added::Yes),
    ] {
        assert_eq!(add(&mut pdf, Kind::Png, bytes, Rotation::None), expected);
    }
    let pages = super::render::pages(&pdf.finish().unwrap());
    assert_eq!(pages.len(), 2);
}

#[test]
fn when_every_file_is_broken_there_is_no_pdf() {
    let mut pdf = Pdf::new(Layout::Grid);
    let broken = png(300, 300)[..200].to_vec();
    assert_eq!(
        add(&mut pdf, Kind::Png, broken, Rotation::None),
        Added::Skipped
    );
    assert_eq!(pdf.finish(), Ok(Vec::new()));
}
