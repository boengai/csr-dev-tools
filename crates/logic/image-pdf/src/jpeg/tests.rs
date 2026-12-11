use super::*;
use crate::tests::fixtures::{EOI, SCAN, SOI, cat, exif, jpeg, segment, small_jpeg, sof, sos};

fn header(bytes: impl AsRef<[u8]>) -> Header {
    read(bytes.as_ref()).unwrap()
}

fn rejected(bytes: impl AsRef<[u8]>) -> bool {
    read(bytes.as_ref()).is_none()
}

#[test]
fn the_frame_and_what_it_holds_are_read() {
    let found = header(jpeg(&[], &SCAN, 40, 30));
    assert_eq!(
        (
            found.width,
            found.height,
            found.components,
            found.orientation
        ),
        (40, 30, 3, 1)
    );
    assert_eq!(found.icc, None);
    // The sides are not mixed up, and take the whole of two bytes.
    let tall = header(jpeg(&[], &SCAN, 0x0102, 0x0304));
    assert_eq!((tall.width, tall.height), (0x0102, 0x0304));
    for components in [1, 3, 4] {
        let bytes = cat(&[&SOI, &sof(4, 3, components, 0xC0), &sos(), &SCAN, &EOI]);
        assert_eq!(header(bytes).components, components);
    }
}

#[test]
fn a_file_with_nothing_to_drop_is_handed_on_as_it_is() {
    let bytes = small_jpeg(&[&exif(6, false)]);
    assert_eq!(header(bytes.clone()).bytes, bytes);
}

#[test]
fn the_orientation_is_read_after_other_segments_and_once() {
    let app0 = segment(0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    let comment = segment(0xFE, b"hello");
    let first = header(small_jpeg(&[&app0, &comment, &exif(6, true)]));
    assert_eq!(first.orientation, 6);
    // Only the first Exif segment counts, even when it says nothing.
    let nothing = segment(0xE1, b"Exif\0\0");
    let twice = header(small_jpeg(&[&nothing, &exif(6, true)]));
    assert_eq!(twice.orientation, 1);
    // And one that is not Exif is not read.
    let mut not_exif = exif(6, true)[4..].to_vec();
    not_exif[0] = b'X';
    let other = segment(0xE1, &not_exif);
    assert_eq!(header(small_jpeg(&[&other])).orientation, 1);
}

#[test]
fn an_exif_segment_that_reaches_past_its_own_end_says_nothing() {
    // The orientation entry lies in the bytes of the next segment.
    let exif = exif(6, true);
    let short = segment(0xE1, &exif[4..4 + 6 + 10]);
    let found = header(small_jpeg(&[&short]));
    assert_eq!(found.orientation, 1);
    let bare = segment(0xE1, b"Exif\0");
    assert_eq!(header(small_jpeg(&[&bare])).orientation, 1);
}

#[test]
fn fill_bytes_before_a_marker_of_the_header_are_dropped_and_the_scan_is_not_touched() {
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
    let found = header(filled);
    assert_eq!(found.bytes, clean);
    assert_eq!(found.orientation, 6);
    let scan = [0xFF, 0x00, 0xFF, 0xFF, 0xD0, 0x01, 0xFF, 0xFF, 0xFF, 0xD9];
    let kept = header(cat(&[
        &SOI,
        &[0xFF, 0xFF],
        &sof(4, 3, 3, 0xC0),
        &sos(),
        &scan,
    ]));
    assert_eq!(kept.bytes[kept.bytes.len() - scan.len()..], scan);
    assert_eq!(
        kept.bytes.len(),
        2 + sof(4, 3, 3, 0xC0).len() + sos().len() + scan.len()
    );
}

#[test]
fn fill_bytes_before_the_scan_header_are_dropped_too() {
    let clean = small_jpeg(&[]);
    let filled = cat(&[
        &SOI,
        &sof(4, 3, 3, 0xC0),
        &[0xFF, 0xFF],
        &sos(),
        &SCAN,
        &EOI,
    ]);
    assert_eq!(header(filled).bytes, clean);
}

#[test]
fn the_markers_without_a_length_are_kept_and_skipped() {
    for marker in [0x01, 0xD0, 0xD7] {
        let with = cat(&[
            &SOI,
            &[0xFF, marker],
            &sof(4, 3, 3, 0xC0),
            &sos(),
            &SCAN,
            &EOI,
        ]);
        assert_eq!(header(with.clone()).bytes, with, "{marker:#x}");
        // Not at the start of the header, and with fill bytes before it.
        let later = cat(&[
            &SOI,
            &segment(0xFE, b"a comment"),
            &[0xFF, marker],
            &[0xFF, marker],
            &sof(4, 3, 3, 0xC0),
            &sos(),
            &SCAN,
            &EOI,
        ]);
        assert_eq!(header(later.clone()).bytes, later, "{marker:#x} later");
    }
    assert!(rejected(cat(&[
        &SOI,
        &[0xFF, 0xD8],
        &sof(4, 3, 3, 0xC0),
        &sos(),
        &SCAN
    ])));
}

#[test]
fn a_header_the_reader_cannot_use_is_refused() {
    let frame = sof(4, 3, 3, 0xC0);
    assert!(rejected(vec![]));
    assert!(rejected(vec![0xFF, 0xD8, 0xFF]));
    assert!(rejected(b"GIF89a......"));
    assert!(rejected(cat(&[&[0xFF, 0xD9, 0, 0], &frame, &sos(), &SCAN])));
    // A byte that is no marker where one is due, and a zero marker.
    assert!(rejected(cat(&[&SOI, &[1, 2, 3, 4], &frame, &sos(), &SCAN])));
    assert!(rejected(cat(&[&SOI, &[0xFF, 0x00], &frame, &sos(), &SCAN])));
    // The end of the image, and the segments of the other codings, before a frame.
    assert!(rejected(cat(&[&SOI, &[0xFF, 0xD9], &frame, &sos(), &SCAN])));
    for marker in [0xC8, 0xCC] {
        assert!(rejected(cat(&[
            &SOI,
            &segment(marker, &[0, 0]),
            &frame,
            &sos(),
            &SCAN
        ])));
    }
    // A scan before any frame, and a second frame.
    assert!(rejected(cat(&[&SOI, &sos(), &SCAN, &EOI])));
    assert!(rejected(cat(&[&SOI, &frame, &frame, &sos(), &SCAN])));
    // A header that never reaches a scan.
    assert!(rejected(cat(&[&SOI, &frame, &EOI])));
    assert!(rejected(cat(&[&SOI, &frame])));
}

#[test]
fn a_segment_longer_than_the_file_or_shorter_than_its_own_length_field_is_refused() {
    let frame = sof(4, 3, 3, 0xC0);
    assert!(rejected(cat(&[&SOI, &[0xFF, 0xE1, 0xFF, 0xFF, 1, 2, 3]])));
    assert!(rejected(cat(&[
        &SOI,
        &[0xFF, 0xE1, 0, 1],
        &frame,
        &sos(),
        &SCAN
    ])));
    assert!(rejected(cat(&[
        &SOI,
        &[0xFF, 0xE1, 0, 0],
        &frame,
        &sos(),
        &SCAN
    ])));
    // A length of 2 is a segment of no payload, and is fine.
    assert!(!rejected(cat(&[
        &SOI,
        &[0xFF, 0xE1, 0, 2],
        &frame,
        &sos(),
        &SCAN
    ])));
    // One byte past the end of the file.
    let mut cut = cat(&[&SOI, &frame, &sos(), &SCAN]);
    cut.truncate(2 + frame.len() + 3);
    assert!(rejected(cut));
}

#[test]
fn a_frame_must_be_baseline_8_bit_of_one_three_or_four_components() {
    let ok = |marker: u8| cat(&[&SOI, &sof(4, 3, 3, marker), &sos(), &SCAN, &EOI]);
    for marker in [0xC0, 0xC1, 0xC2] {
        assert!(!rejected(ok(marker)), "{marker:#x}");
    }
    for marker in [0xC3, 0xC5, 0xC9, 0xCA] {
        // A frame of another coding is a segment the walk steps over: no frame.
        assert!(rejected(ok(marker)), "{marker:#x}");
    }
    assert!(rejected(jpeg(&[], &SCAN, 0, 3)));
    assert!(rejected(jpeg(&[], &SCAN, 4, 0)));
    assert!(!rejected(jpeg(&[], &SCAN, 1, 1)));
    assert!(rejected(cat(&[&SOI, &sof(4, 3, 2, 0xC0), &sos(), &SCAN])));
    assert!(rejected(cat(&[&SOI, &sof(4, 3, 5, 0xC0), &sos(), &SCAN])));
    assert!(rejected(cat(&[&SOI, &sof(4, 3, 0, 0xC0), &sos(), &SCAN])));
    // Precision 12, and a length that does not fit the components, either way.
    let mut payload = vec![12, 0, 3, 0, 4, 3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0];
    assert!(rejected(cat(&[
        &SOI,
        &segment(0xC0, &payload),
        &sos(),
        &SCAN
    ])));
    payload[0] = 8;
    assert!(!rejected(cat(&[
        &SOI,
        &segment(0xC0, &payload),
        &sos(),
        &SCAN
    ])));
    let mut longer = payload.clone();
    longer.push(0);
    assert!(rejected(cat(&[
        &SOI,
        &segment(0xC0, &longer),
        &sos(),
        &SCAN
    ])));
    payload.pop();
    assert!(rejected(cat(&[
        &SOI,
        &segment(0xC0, &payload),
        &sos(),
        &SCAN
    ])));
    assert!(rejected(cat(&[
        &SOI,
        &segment(0xC0, &[8, 0, 3]),
        &sos(),
        &SCAN
    ])));
}

#[test]
fn some_scan_data_has_to_stand_behind_the_scan_header() {
    let frame = sof(4, 3, 3, 0xC0);
    let with = |scan: &[u8]| cat(&[&SOI, &frame, &sos(), scan]);
    assert!(rejected(with(&[])));
    assert!(rejected(with(&EOI)));
    assert!(
        !rejected(with(&[0xFF, 0xD9, 0])),
        "EOI only counts as the last two bytes"
    );
    assert!(!rejected(with(&[1])));
    assert!(!rejected(with(&[1, 2])));
    assert!(!rejected(with(&[0xFF, 0xD8])));
    assert!(!rejected(with(&[1, 0xFF, 0xD9])));
    assert!(!rejected(with(&[0xFF, 0xD9, 0xFF, 0xD9])));
}

mod profile;
