//! The PDF as a reader finds it: its pages, their turns and the images each
//! one paints. The two cases of `main`'s journey, and its rules.

mod fixtures;
mod jpeg_files;
mod orientation;
mod png_files;
mod profiles;
mod render;
mod shim;

use super::*;
use lopdf::{Document, Object};

/// A solid PNG of `width` by `height`.
fn png(width: u32, height: u32, shade: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![shade; (width * height) as usize])
        .unwrap();
    writer.finish().unwrap();
    bytes
}

fn make(layout: Layout, images: &[(u32, u32, Rotation)]) -> Vec<u8> {
    let mut pdf = Pdf::new(layout);
    for (shade, &(width, height, rotation)) in (0..).zip(images) {
        pdf.add(Kind::Png, png(width, height, shade), rotation)
            .unwrap();
    }
    pdf.finish().unwrap()
}

/// Each page's `/Rotate`, its media box and the number of images it paints.
fn pages(bytes: &[u8]) -> Vec<(i64, Vec<f32>, usize)> {
    let document = Document::load_mem(bytes).unwrap();
    document
        .get_pages()
        .into_values()
        .map(|id| {
            let page = document.get_dictionary(id).unwrap();
            assert!(page.get(b"ArtBox").is_err(), "the placeholder is gone");
            let rotate = page.get(b"Rotate").map_or(0, |r| r.as_i64().unwrap());
            let media = page
                .get(b"MediaBox")
                .and_then(Object::as_array)
                .unwrap()
                .iter()
                .map(|n| n.as_float().unwrap())
                .collect();
            let content = document.get_page_content(id);
            let painted = lopdf::content::Content::decode(&content)
                .unwrap()
                .operations
                .iter()
                .filter(|op| op.operator == "Do")
                .count();
            (rotate, media, painted)
        })
        .collect()
}

fn a4(rotate: i64, images: usize) -> (i64, Vec<f32>, usize) {
    (rotate, vec![0.0, 0.0, 595.0, 842.0], images)
}

#[test]
fn one_image_to_a_page_each_turned_as_asked() {
    let bytes = make(
        Layout::OnePerPage,
        &[
            (40, 20, Rotation::Quarter),
            (10, 30, Rotation::None),
            (8, 8, Rotation::Half),
            (9, 8, Rotation::ThreeQuarters),
        ],
    );
    assert_eq!(pages(&bytes), [a4(90, 1), a4(0, 1), a4(180, 1), a4(270, 1)]);
}

#[test]
fn the_grid_puts_four_to_a_page_and_turns_none() {
    let turned = (4, 4, Rotation::Quarter);
    assert_eq!(pages(&make(Layout::Grid, &[turned; 2])), [a4(0, 2)]);
    assert_eq!(pages(&make(Layout::Grid, &[turned; 4])), [a4(0, 4)]);
    assert_eq!(
        pages(&make(Layout::Grid, &[turned; 5])),
        [a4(0, 4), a4(0, 1)]
    );
    // One image alone on a page of the grid is still upright.
    assert_eq!(pages(&make(Layout::Grid, &[turned])), [a4(0, 1)]);
}

#[test]
fn no_images_make_no_pdf() {
    for layout in [Layout::OnePerPage, Layout::Grid] {
        assert_eq!(Pdf::new(layout).finish(), Ok(Vec::new()));
    }
}

#[test]
fn a_file_that_cannot_be_read_is_the_error_and_is_not_added() {
    let mut pdf = Pdf::new(Layout::OnePerPage);
    let broken = b"not really a png".to_vec();
    assert_eq!(
        pdf.add(Kind::Png, broken.clone(), Rotation::None),
        Err(Error::Failed)
    );
    assert_eq!(
        pdf.add(Kind::Jpeg, broken, Rotation::None),
        Err(Error::Jpeg("SOI not found in JPEG"))
    );
    assert_eq!(pdf.finish(), Ok(Vec::new()));
}

#[test]
fn a_names_end_says_what_a_file_is() {
    assert_eq!(Kind::of("a.png"), Some(Kind::Png));
    assert_eq!(Kind::of("A.PNG"), Some(Kind::Png));
    assert_eq!(Kind::of("a.jpg"), Some(Kind::Jpeg));
    assert_eq!(Kind::of("a.b.JpEg"), Some(Kind::Jpeg));
    assert_eq!(Kind::of(".jpg"), Some(Kind::Jpeg));
    for name in ["png", "a.png.txt", "apng", "a.webp", ""] {
        assert_eq!(Kind::of(name), None, "{name}");
    }
}

#[test]
fn a_turn_is_a_quarter_more_each_time() {
    let mut rotation = Rotation::default();
    let mut seen = Vec::new();
    for _ in 0..5 {
        seen.push(rotation.degrees());
        rotation = rotation.next();
    }
    assert_eq!(seen, [0, 90, 180, 270, 0]);
}

#[test]
fn what_the_person_is_told() {
    let said = |error: Error| error.to_string();
    assert_eq!(said(Error::Failed), "Failed to generate PDF");
    assert_eq!(said(Error::Animated), "Animated PNGs are not supported");
    assert_eq!(said(Error::Jpeg("Invalid JPEG")), "Invalid JPEG");
    assert_eq!(
        said(Error::TooLarge {
            width: 20_000,
            height: 3
        }),
        "Image is too large: 20000 × 3 pixels"
    );
}

#[test]
fn the_file_carries_no_tags_and_no_metadata_stream() {
    let bytes = make(Layout::OnePerPage, &[(4, 4, Rotation::None)]);
    let document = Document::load_mem(&bytes).unwrap();
    let catalog = document.catalog().unwrap();
    for key in [&b"StructTreeRoot"[..], b"MarkInfo", b"Metadata"] {
        assert!(
            catalog.get(key).is_err(),
            "{}",
            String::from_utf8_lossy(key)
        );
    }
}

#[test]
fn the_images_of_one_pdf_share_one_allowance() {
    assert_eq!(Pdf::new(Layout::Grid).room, 250_000_000);
    let mut pdf = Pdf {
        room: 32,
        ..Pdf::new(Layout::Grid)
    };
    for _ in 0..2 {
        pdf.add(Kind::Png, png(4, 4, 0), Rotation::None).unwrap();
    }
    assert_eq!(
        pdf.add(Kind::Png, png(1, 1, 0), Rotation::None),
        Err(Error::TooLargeTogether)
    );
    assert_eq!(
        Error::TooLargeTogether.to_string(),
        "Images are too large together"
    );
}
