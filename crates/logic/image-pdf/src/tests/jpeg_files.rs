//! JPEG files the reader has to leave out, and the fill bytes it has to
//! take: `main`'s `readJpeg` cases. A header with nothing behind it, which the
//! reader can tell, is left out of the PDF; whether the data decodes is for the
//! browser to say, and the Tool asks it.

use lopdf::{Document, Object};

use super::fixtures::{EOI, SCAN, SOI, cat, exif, jpeg, segment, small_jpeg, sof, sos};
use super::shim::add;
use crate::Added;
use crate::{Kind, Layout, Pdf, Rotation};

fn takes(bytes: Vec<u8>) -> bool {
    let mut pdf = Pdf::new(Layout::OnePerPage);
    add(&mut pdf, Kind::Jpeg, bytes, Rotation::None) == Added::Yes
}

#[test]
fn a_sound_jpeg_is_taken_whatever_its_frame() {
    for marker in [0xC0, 0xC1, 0xC2] {
        let bytes = cat(&[&SOI, &sof(4, 3, 3, marker), &sos(), &SCAN, &EOI]);
        assert!(takes(bytes), "{marker:#x}");
    }
}

#[test]
fn one_component_and_four_are_taken() {
    let grey_scan = segment(0xDA, &[1, 1, 0, 0, 63, 0]);
    assert!(takes(cat(&[
        &SOI,
        &sof(4, 3, 1, 0xC0),
        &grey_scan,
        &SCAN,
        &EOI
    ])));
    assert!(takes(cat(&[
        &SOI,
        &sof(4, 3, 4, 0xC0),
        &sos(),
        &SCAN,
        &EOI
    ])));
}

#[test]
fn what_cannot_be_a_jpeg_is_left_out() {
    let twelve_bit = segment(
        0xC1,
        &[12, 0, 3, 0, 4, 3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0],
    );
    let wrong_length = segment(0xC0, &[8, 0, 3, 0, 4, 3, 1, 0x11, 0]);
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", vec![]),
        ("not a JPEG", b"GIF89a......".to_vec()),
        ("text", b"not really a jpg".to_vec()),
        ("SOI alone", SOI.to_vec()),
        ("no SOF", cat(&[&SOI, &sos(), &SCAN, &EOI])),
        ("no SOS", cat(&[&SOI, &sof(4, 3, 3, 0xC0), &EOI])),
        (
            "a header with no scan data behind it",
            cat(&[&SOI, &sof(4, 3, 3, 0xC0), &sos(), &EOI]),
        ),
        (
            "a header with nothing at all behind it",
            cat(&[&SOI, &sof(4, 3, 3, 0xC0), &sos()]),
        ),
        (
            "a segment longer than the file",
            cat(&[&SOI, &[0xFF, 0xE1, 0xFF, 0xFF, 1, 2, 3]]),
        ),
        (
            "a segment length under 2",
            cat(&[
                &SOI,
                &[0xFF, 0xE1, 0, 1],
                &sof(4, 3, 3, 0xC0),
                &sos(),
                &SCAN,
            ]),
        ),
        ("a zero width", jpeg(&[], &SCAN, 0, 3)),
        ("a zero height", jpeg(&[], &SCAN, 4, 0)),
        (
            "two components",
            cat(&[&SOI, &sof(4, 3, 2, 0xC0), &sos(), &SCAN, &EOI]),
        ),
        (
            "a lossless frame",
            cat(&[&SOI, &sof(4, 3, 3, 0xC3), &sos(), &SCAN, &EOI]),
        ),
        (
            "an arithmetic-coded frame",
            cat(&[&SOI, &sof(4, 3, 3, 0xC9), &sos(), &SCAN, &EOI]),
        ),
        (
            "a DAC segment ahead of the frame",
            cat(&[
                &SOI,
                &segment(0xCC, &[0, 0]),
                &sof(4, 3, 3, 0xC0),
                &sos(),
                &SCAN,
                &EOI,
            ]),
        ),
        (
            "a 12-bit frame",
            cat(&[&SOI, &twelve_bit, &sos(), &SCAN, &EOI]),
        ),
        (
            "a frame segment of the wrong length",
            cat(&[&SOI, &wrong_length, &sos(), &SCAN, &EOI]),
        ),
    ];
    for (label, bytes) in cases {
        assert!(!takes(bytes), "{label}");
    }
}

/// The bytes of the first DCT stream the PDF holds.
fn held(pdf: &[u8]) -> Vec<u8> {
    let document = Document::load_mem(pdf).unwrap();
    document
        .objects
        .values()
        .find_map(|object| match object {
            Object::Stream(stream) if stream.filters().is_ok_and(|f| f == [b"DCTDecode"]) => {
                Some(stream.content.clone())
            }
            _ => None,
        })
        .unwrap()
}

fn pdf_of(bytes: Vec<u8>) -> Vec<u8> {
    let mut pdf = Pdf::new(Layout::OnePerPage);
    assert_eq!(add(&mut pdf, Kind::Jpeg, bytes, Rotation::None), Added::Yes);
    pdf.finish().unwrap()
}

#[test]
fn fill_bytes_before_the_markers_of_the_header_are_dropped() {
    let clean = small_jpeg(&[&exif(6, false)]);
    let filled = cat(&[
        &SOI,
        &[0xFF, 0xFF, 0xFF],
        &exif(6, false),
        &[0xFF, 0xFF],
        &sof(4, 3, 3, 0xC0),
        &[0xFF],
        &sos(),
        &SCAN,
        &EOI,
    ]);
    assert_eq!(held(&pdf_of(filled)), clean);
}

#[test]
fn entropy_coded_data_is_left_alone_even_where_it_looks_like_fill_bytes() {
    let scan = [
        0xFF, 0x00, 0xFF, 0x00, 0xFF, 0xFF, 0xD0, 0x01, 0xFF, 0xFF, 0xFF, 0xD9,
    ];
    let bytes = cat(&[&SOI, &[0xFF, 0xFF], &sof(4, 3, 3, 0xC0), &sos(), &scan]);
    let held = held(&pdf_of(bytes));
    assert!(held.ends_with(&scan));
    assert_eq!(
        held.len(),
        2 + sof(4, 3, 3, 0xC0).len() + sos().len() + scan.len()
    );
}

#[test]
fn a_long_run_of_fill_bytes_takes_no_time_to_speak_of() {
    let fill = vec![0xFF; 200_000];
    assert!(takes(cat(&[
        &SOI,
        &fill,
        &sof(4, 3, 3, 0xC0),
        &sos(),
        &SCAN,
        &EOI
    ])));
}
