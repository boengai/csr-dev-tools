//! A colour profile carried into the PDF: `[/ICCBased <stream>]` for the image
//! instead of a bare device colour space, so a viewer converts a wide-gamut
//! image. The pixels are not touched, and images that share a profile share one
//! stream. `main`'s ICC cases, read back from the PDF.

use lopdf::{Document, Object, ObjectId};

use super::fixtures::{
    EOI, PngSpec, SCAN, SOI, cat, chunk, display_profile, exif, icc_profile, icc_segment,
    iccp_chunk, jpeg, noise, scanlines, small_jpeg, sof, sos, zlib,
};
use super::render::xobjects;
use super::shim::add;
use crate::Added;
use crate::{Kind, Layout, Pdf, Rotation};

/// The colour space of each image in the PDF, in the order of their pages: the
/// profile stream it names and the number of components that stream says, or
/// `None` for a device colour space.
fn spaces(pdf: &[u8]) -> Vec<Option<(ObjectId, i64)>> {
    let document = Document::load_mem(pdf).unwrap();
    let mut images: Vec<(ObjectId, Option<(ObjectId, i64)>)> = Vec::new();
    for (id, object) in &document.objects {
        let Object::Stream(stream) = object else {
            continue;
        };
        if stream.dict.get(b"Subtype").and_then(Object::as_name).ok() != Some(&b"Image"[..]) {
            continue;
        }
        // krilla keeps a profiled colour space as an object of its own.
        let space = document
            .dereference(stream.dict.get(b"ColorSpace").unwrap())
            .unwrap()
            .1;
        let profile = space.as_array().ok().map(|array| {
            assert_eq!(array[0].as_name().unwrap(), b"ICCBased");
            let profile = array[1].as_reference().unwrap();
            let held = document.get_object(profile).unwrap().as_stream().unwrap();
            (profile, held.dict.get(b"N").unwrap().as_i64().unwrap())
        });
        images.push((*id, profile));
    }
    // The order the pages paint them in.
    let order: Vec<ObjectId> = document
        .get_pages()
        .into_values()
        .map(|page| {
            let images = xobjects(&document, page);
            images.iter().next().unwrap().1.as_reference().unwrap()
        })
        .collect();
    order
        .into_iter()
        .map(|id| images.iter().find(|(image, _)| *image == id).unwrap().1)
        .collect()
}

fn pdf_of(files: Vec<(Kind, Vec<u8>)>) -> Vec<u8> {
    let mut pdf = Pdf::new(Layout::OnePerPage);
    for (kind, bytes) in files {
        assert_eq!(add(&mut pdf, kind, bytes, Rotation::None), Added::Yes);
    }
    pdf.finish().unwrap()
}

fn png_with(after: Vec<Vec<u8>>, color_type: u8) -> Vec<u8> {
    let channels = match color_type {
        0 | 3 => 1,
        _ => 3,
    };
    let mut spec = PngSpec {
        color_type,
        after,
        idat: Some(zlib(&scanlines(4, 4, channels, |x, y, c| {
            noise(x, y, c) % 2
        }))),
        ..PngSpec::new(4, 4)
    };
    if color_type == 3 {
        spec.after.push(chunk("PLTE", &[0, 0, 0, 255, 255, 255]));
    }
    spec.build()
}

#[test]
fn a_colour_png_carries_its_rgb_profile() {
    let bytes = pdf_of(vec![(
        Kind::Png,
        png_with(vec![iccp_chunk(&display_profile("RGB "))], 2),
    )]);
    assert!(matches!(spaces(&bytes)[..], [Some((_, 3))]));
}

#[test]
fn a_palette_png_carries_its_rgb_profile_too() {
    let bytes = pdf_of(vec![(
        Kind::Png,
        png_with(vec![iccp_chunk(&display_profile("RGB "))], 3),
    )]);
    assert!(matches!(spaces(&bytes)[..], [Some((_, 3))]));
}

#[test]
fn a_grey_png_carries_none_because_it_is_written_as_rgb() {
    let with_rgb = png_with(vec![iccp_chunk(&display_profile("RGB "))], 0);
    let with_grey = png_with(vec![iccp_chunk(&display_profile("GRAY"))], 0);
    let bytes = pdf_of(vec![(Kind::Png, with_rgb), (Kind::Png, with_grey)]);
    assert_eq!(spaces(&bytes), [None, None]);
}

#[test]
fn a_profile_that_cannot_back_the_colour_is_not_carried() {
    let flawed = |profile: Vec<u8>| png_with(vec![iccp_chunk(&profile)], 2);
    let mut no_signature = display_profile("RGB ");
    no_signature[36] = 0;
    let unreadable = chunk("iCCP", &cat(&[b"test", &[0, 0], &[1, 2, 3, 4, 5, 6]]));
    let bytes = pdf_of(vec![
        (Kind::Png, flawed(display_profile("GRAY"))),
        (
            Kind::Png,
            flawed(icc_profile("CMYK", "prtr", 224, &["A2B0"])),
        ),
        (
            Kind::Png,
            flawed(icc_profile("RGB ", "link", 224, &["A2B0"])),
        ),
        (Kind::Png, flawed(no_signature)),
        (Kind::Png, png_with(vec![unreadable], 2)),
        (Kind::Png, png_with(vec![], 2)),
    ]);
    assert_eq!(spaces(&bytes), [None; 6]);
}

#[test]
fn images_that_share_a_profile_share_one_stream() {
    let ours = display_profile("RGB ");
    let mut other = display_profile("RGB ");
    other[100] = 1;
    let bytes = pdf_of(vec![
        (Kind::Png, png_with(vec![iccp_chunk(&ours)], 2)),
        (Kind::Png, png_with(vec![iccp_chunk(&ours)], 3)),
        (Kind::Jpeg, small_jpeg(&[&icc_segment(&ours, 1, 1)])),
        (Kind::Png, png_with(vec![iccp_chunk(&other)], 2)),
    ]);
    let spaces = spaces(&bytes);
    let stream = |at: usize| spaces[at].unwrap().0;
    assert_eq!((stream(0), stream(1)), (stream(2), stream(2)));
    assert_ne!(stream(0), stream(3));
}

#[test]
fn a_jpeg_carries_its_profile_whole_or_in_chunks() {
    let profile = icc_profile("RGB ", "mntr", 300, &super::fixtures::RGB_TAGS);
    let whole = small_jpeg(&[&icc_segment(&profile, 1, 1)]);
    let first = icc_segment(&profile[..100], 1, 2);
    let second = icc_segment(&profile[100..], 2, 2);
    let in_order = small_jpeg(&[&first, &second]);
    let reversed = small_jpeg(&[&second, &first]);
    let missing = small_jpeg(&[&first]);
    let repeated = small_jpeg(&[&first, &first, &second]);
    let bytes = pdf_of(
        [whole, in_order, reversed, missing, repeated]
            .into_iter()
            .map(|jpeg| (Kind::Jpeg, jpeg))
            .collect(),
    );
    let spaces = spaces(&bytes);
    assert!(matches!(
        spaces[..3],
        [Some((_, 3)), Some((_, 3)), Some((_, 3))]
    ));
    assert_eq!(spaces[3..], [None, None]);
    assert!(
        spaces[0] == spaces[1] && spaces[1] == spaces[2],
        "one stream"
    );
}

#[test]
fn a_grey_jpeg_carries_a_grey_profile_and_a_colour_one_does_not() {
    let grey_scan = segment_scan();
    let grey = |profile: &[u8]| {
        cat(&[
            &SOI,
            &icc_segment(profile, 1, 1),
            &sof(4, 3, 1, 0xC0),
            &grey_scan,
            &SCAN,
            &EOI,
        ])
    };
    let colour = |profile: &[u8]| small_jpeg(&[&icc_segment(profile, 1, 1)]);
    let bytes = pdf_of(vec![
        (Kind::Jpeg, grey(&display_profile("GRAY"))),
        (Kind::Jpeg, grey(&display_profile("RGB "))),
        (Kind::Jpeg, colour(&display_profile("GRAY"))),
    ]);
    let spaces = spaces(&bytes);
    assert!(matches!(spaces[0], Some((_, 1))));
    assert_eq!(spaces[1..], [None, None]);
}

fn segment_scan() -> Vec<u8> {
    super::fixtures::segment(0xDA, &[1, 1, 0, 0, 63, 0])
}

#[test]
fn a_cmyk_jpeg_stays_plain_device_colour() {
    let profile = icc_profile("CMYK", "prtr", 224, &["A2B0"]);
    let bytes = cat(&[
        &SOI,
        &icc_segment(&profile, 1, 1),
        &sof(4, 3, 4, 0xC0),
        &sos(),
        &SCAN,
        &EOI,
    ]);
    assert_eq!(spaces(&pdf_of(vec![(Kind::Jpeg, bytes)])), [None]);
}

#[test]
fn a_jpeg_without_a_profile_is_plain_device_colour() {
    let with_exif = jpeg(&[&exif(6, false)], &SCAN, 4, 3);
    assert_eq!(spaces(&pdf_of(vec![(Kind::Jpeg, with_exif)])), [None]);
}
