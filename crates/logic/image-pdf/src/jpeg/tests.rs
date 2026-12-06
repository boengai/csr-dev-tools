use super::*;

/// The start of a baseline JPEG: a frame of `channels` and its first scan.
fn header(width: u16, height: u16, channels: u8) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xC0];
    bytes.extend((8 + 3 * u16::from(channels)).to_be_bytes());
    bytes.push(8);
    bytes.extend(height.to_be_bytes());
    bytes.extend(width.to_be_bytes());
    bytes.push(channels);
    for id in 1..=channels {
        bytes.extend([id, 0x11, 0]);
    }
    bytes.extend([0xFF, 0xDA]);
    bytes.extend((6 + 2 * u16::from(channels)).to_be_bytes());
    bytes.push(channels);
    for id in 1..=channels {
        bytes.extend([id, 0]);
    }
    bytes.extend([0, 63, 0, 0xFF, 0xD9]);
    bytes
}

#[test]
fn grey_colour_and_cmyk_are_taken_with_the_frames_sides() {
    for channels in [1, 3, 4] {
        let bytes = header(40, 30, channels);
        assert_eq!(frame_sides(&bytes), Ok((40, 30)), "{channels}");
        assert_eq!(image(bytes).map(|image| image.size()), Ok((40, 30)));
    }
}

#[test]
fn segments_before_the_frame_are_stepped_over() {
    // An application segment, and a Huffman table, whose marker is in the
    // frames' range.
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE1, 0, 4, 1, 2, 0xFF, 0xC4, 0, 3, 9];
    bytes.extend_from_slice(&header(5, 6, 3)[2..]);
    assert_eq!(frame_sides(&bytes), Ok((5, 6)));
}

#[test]
fn what_pdf_lib_says_of_a_header_it_cannot_use() {
    let said = |bytes: &[u8]| frame_sides(bytes).err().map(|error| error.to_string());
    let short = "Offset is outside the bounds of the DataView";
    assert_eq!(said(b"").as_deref(), Some(short));
    assert_eq!(said(b"\xFF").as_deref(), Some(short));
    assert_eq!(said(b"\x89PNG").as_deref(), Some("SOI not found in JPEG"));
    // Nothing after the start, and a file whose segments run out.
    assert_eq!(said(b"\xFF\xD8").as_deref(), Some("Invalid JPEG"));
    assert_eq!(
        said(b"\xFF\xD8\xFF\xE0\x00\x02").as_deref(),
        Some("Invalid JPEG")
    );
    assert_eq!(said(b"\xFF\xD8\xFF").as_deref(), Some(short));
    assert_eq!(
        said(b"\xFF\xD8\xFF\xC0\0\x11\x08\0").as_deref(),
        Some(short)
    );
    assert_eq!(
        said(b"\xFF\xD8\xFF\xC0\0\x11\x08\0\x01\0\x01").as_deref(),
        Some(short)
    );
    assert_eq!(
        said(&header(1, 1, 2)).as_deref(),
        Some("Unknown JPEG channel.")
    );
}

#[test]
fn a_side_over_the_readers_limit_is_refused() {
    for (width, height) in [(16_385, 1), (1, 16_385)] {
        assert_eq!(
            image(header(width, height, 3)).err(),
            Some(Error::TooLarge {
                width: width.into(),
                height: height.into()
            })
        );
    }
    assert!(image(header(16_384, 16_384, 3)).is_ok());
}

#[test]
fn a_frame_the_reader_cannot_use_fails() {
    // A header that ends with the frame: no scan follows it.
    let mut bytes = header(4, 4, 3);
    bytes.truncate(2 + 2 + 17);
    assert_eq!(frame_sides(&bytes), Ok((4, 4)));
    assert_eq!(image(bytes).err(), Some(Error::Failed));
}

#[test]
fn the_pdf_holds_the_jpegs_own_bytes() {
    let jpeg = header(4, 4, 3);
    let mut pdf = crate::Pdf::new(crate::Layout::OnePerPage);
    pdf.add(crate::Kind::Jpeg, jpeg.clone(), crate::Rotation::None)
        .unwrap();
    let document = lopdf::Document::load_mem(&pdf.finish().unwrap()).unwrap();
    let held = document.objects.values().any(|object| {
        object.as_stream().is_ok_and(|stream| {
            stream.filters().is_ok_and(|f| f == [b"DCTDecode"]) && stream.content == jpeg
        })
    });
    assert!(held);
}

#[test]
fn half_a_jpegs_bytes_come_out_of_the_allowance() {
    let jpeg = header(4, 4, 3);
    let mut pdf = crate::Pdf {
        room: u64::try_from(jpeg.len()).unwrap() / 2,
        ..crate::Pdf::new(crate::Layout::Grid)
    };
    let mut add = || pdf.add(crate::Kind::Jpeg, jpeg.clone(), crate::Rotation::None);
    assert_eq!(add(), Ok(()));
    assert_eq!(add(), Err(Error::TooLargeTogether));
}
