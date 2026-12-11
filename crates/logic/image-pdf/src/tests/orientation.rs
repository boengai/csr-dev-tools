//! A JPEG's EXIF orientation and the person's turn, in both layouts, judged on
//! the pixels of the page as a viewer shows it: each of the eight orientations
//! puts the stored picture's red top left and blue top right where the browser
//! puts them on the thumbnail (`main`'s `MARKS_BY_ORIENTATION`), turned further
//! by the card's own rotation.

use super::fixtures::{SCAN, exif, jpeg};
use super::marks::{Crop, Marks, marked};
use super::render::{Raster, pages};
use crate::{Kind, Layout, Pdf, Rotation};

/// Where the stored top left (red) and top right (blue) mark appear when the
/// browser draws the thumbnail, per orientation 1 to 8.
const MARKS: [(&str, &str); 8] = [
    ("tl", "tr"),
    ("tr", "tl"),
    ("br", "bl"),
    ("bl", "br"),
    ("tl", "bl"),
    ("tr", "br"),
    ("br", "tr"),
    ("bl", "tl"),
];

const TURNS: [Rotation; 4] = [
    Rotation::None,
    Rotation::Quarter,
    Rotation::Half,
    Rotation::ThreeQuarters,
];

/// A corner after `quarters` clockwise turns.
fn turned(corner: &str, quarters: u16) -> &'static str {
    let ring = ["tl", "tr", "br", "bl"];
    let at = ring.iter().position(|c| *c == corner).unwrap();
    ring[(at + usize::from(quarters)) % 4]
}

fn photo(width: u16, height: u16, orientation: u16) -> Vec<u8> {
    jpeg(&[&exif(orientation, false)], &SCAN, width, height)
}

fn make(layout: Layout, files: &[(Vec<u8>, Rotation)]) -> Vec<u8> {
    let mut pdf = Pdf::new(layout);
    for (bytes, rotation) in files {
        pdf.add(Kind::Jpeg, bytes, *rotation).unwrap();
    }
    pdf.finish().unwrap()
}

fn shown(pdf: &[u8], page: usize) -> Raster {
    pages(pdf)[page].render(&marked)
}

const CELL_W: f64 = (595.0 - 72.0 - 18.0) / 2.0;
const CELL_H: f64 = (842.0 - 72.0 - 18.0) / 2.0;

/// The first and the second cell of the grid, from the page's top left.
const CELLS: [Crop; 2] = [
    Crop {
        x0: 36,
        x1: 288,
        y0: 36,
        y1: 412,
    },
    Crop {
        x0: 307,
        x1: 559,
        y0: 36,
        y1: 412,
    },
];

/// The box holds the cell's size in one side, and its centre is the cell's.
fn assert_contained_and_centred(marks: &Marks, cell: (f64, f64, f64, f64), what: &str) {
    let (x, y, width, height) = cell;
    assert!(
        marks.width <= width + 1.5 && marks.height <= height + 1.5,
        "{what}: {marks:?}"
    );
    let fill = (marks.width / width).max(marks.height / height);
    assert!(fill > 0.97, "{what}: as large as the cell holds: {marks:?}");
    assert!(
        (marks.cx - (x + width / 2.0)).abs() < 2.0,
        "{what}: {marks:?}"
    );
    assert!(
        (marks.cy - (y + height / 2.0)).abs() < 2.0,
        "{what}: {marks:?}"
    );
}

#[test]
fn each_orientation_looks_on_the_page_as_it_does_on_the_thumbnail() {
    for (index, (red, blue)) in MARKS.into_iter().enumerate() {
        let orientation = u16::try_from(index + 1).unwrap();
        let bytes = make(
            Layout::OnePerPage,
            &[(photo(96, 96, orientation), Rotation::None)],
        );
        let marks = shown(&bytes, 0).marks(None);
        assert_eq!(
            (marks.red, marks.blue),
            (red, blue),
            "orientation {orientation}"
        );
    }
}

#[test]
fn a_page_turn_comes_on_top_of_the_orientation() {
    for (index, (red, blue)) in MARKS.into_iter().enumerate() {
        let orientation = u16::try_from(index + 1).unwrap();
        for (quarters, rotation) in (0..).zip(TURNS) {
            let bytes = make(
                Layout::OnePerPage,
                &[(photo(96, 96, orientation), rotation)],
            );
            let page = &pages(&bytes)[0];
            // The turn is the page's own, and the orientation is in the picture.
            assert_eq!(page.rotate(), i64::from(rotation.degrees()));
            let marks = page.render(&marked).marks(None);
            assert_eq!(
                (marks.red, marks.blue),
                (turned(red, quarters), turned(blue, quarters)),
                "orientation {orientation}, {} degrees",
                rotation.degrees()
            );
        }
    }
}

#[test]
fn a_wide_photo_on_its_side_stands_up_on_the_page() {
    // Stored 120 by 60: orientations 5 to 8 show it 60 by 120.
    for orientation in 1..=8 {
        let bytes = make(
            Layout::OnePerPage,
            &[(photo(120, 60, orientation), Rotation::None)],
        );
        let marks = shown(&bytes, 0).marks(None);
        assert_eq!(
            marks.height > marks.width,
            orientation >= 5,
            "{orientation}"
        );
        assert_contained_and_centred(&marks, (36.0, 36.0, 523.0, 770.0), "one per page");
    }
}

#[test]
fn the_grid_applies_the_orientation_and_then_the_turn_inside_the_cell() {
    for (index, (red, blue)) in MARKS.into_iter().enumerate() {
        let orientation = u16::try_from(index + 1).unwrap();
        for (quarters, rotation) in (0..).zip(TURNS) {
            let bytes = make(Layout::Grid, &[(photo(120, 60, orientation), rotation)]);
            let page = &pages(&bytes)[0];
            assert_eq!(page.rotate(), 0, "the grid's pages are never turned");
            let marks = page.render(&marked).marks(Some(CELLS[0]));
            let what = format!("orientation {orientation}, {} degrees", rotation.degrees());
            assert_eq!(
                (marks.red, marks.blue),
                (turned(red, quarters), turned(blue, quarters)),
                "{what}"
            );
            // Taller than wide when the picture, orientation and turn together, stand it up.
            let upright = (orientation >= 5) != (quarters % 2 == 1);
            assert_eq!(marks.height > marks.width, upright, "{what}");
            assert_contained_and_centred(&marks, (36.0, 36.0, CELL_W, CELL_H), &what);
        }
    }
}

#[test]
fn a_turned_image_does_not_move_the_ones_beside_it() {
    let bytes = make(
        Layout::Grid,
        &[
            (photo(120, 60, 1), Rotation::Quarter),
            (photo(120, 60, 1), Rotation::None),
        ],
    );
    let raster = shown(&bytes, 0);
    let turned = raster.marks(Some(CELLS[0]));
    assert_eq!((turned.red, turned.blue), ("tr", "br"));
    assert!(turned.height > turned.width);
    let upright = raster.marks(Some(CELLS[1]));
    assert_eq!((upright.red, upright.blue), ("tl", "tr"));
    assert!(upright.width > upright.height);
    assert_contained_and_centred(
        &upright,
        (36.0 + CELL_W + 18.0, 36.0, CELL_W, CELL_H),
        "second cell",
    );
}
