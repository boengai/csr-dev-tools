//! The differential test: `pixel_to_color` and `pixel_under` against what
//! `main`'s `pixelToColor` and `readCanvasColorAt` (`src/utils/color-picker.ts`)
//! answered in Node, over `javascript/corpus.json`. `javascript/corpus.mjs`
//! writes the corpus. The colours cover the corners, every grey and many
//! hues, and the points cover canvases shown at other sizes, points outside
//! them, and every pixel boundary of a small one, where `floor` decides.

use logic_color_picker::{pixel_to_color, pixel_under};
use serde::Deserialize;

#[derive(Deserialize)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
    hex: String,
    rgb: String,
    hsl: String,
}

#[derive(Deserialize)]
struct Point {
    client: (f64, f64),
    color: Color,
    image: (u32, u32),
    pixel: (u32, u32),
    rect: (f64, f64, f64, f64),
}

#[derive(Deserialize)]
struct Corpus {
    colors: Vec<Color>,
    points: Vec<Point>,
}

fn assert_colour(color: &Color) {
    let picked = pixel_to_color(color.r, color.g, color.b);
    let at = (color.r, color.g, color.b);
    assert_eq!(picked.hex, color.hex, "{at:?}");
    assert_eq!(picked.rgb, color.rgb, "{at:?}");
    assert_eq!(picked.hsl, color.hsl, "{at:?}");
}

#[test]
fn a_pixel_is_written_as_main_writes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.colors.len() > 2000, "the corpus is not empty");
    corpus.colors.iter().for_each(assert_colour);
}

#[test]
fn a_point_is_the_pixel_main_reads() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.points.len() > 300, "the corpus is not empty");
    for point in &corpus.points {
        let (left, top, width, height) = point.rect;
        // `readCanvasColorAt` takes a viewport point and subtracts the rect's origin.
        let offset = (point.client.0 - left, point.client.1 - top);
        assert_eq!(
            pixel_under(offset, (width, height), point.image),
            Some(point.pixel),
            "{:?} on {:?}",
            point.client,
            point.image
        );
        assert_colour(&point.color);
    }
}
