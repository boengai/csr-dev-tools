//! The differential test: the size boxes, the size of the canvas with the part
//! of the image drawn on it, and the format a file is written as, against what
//! `main`'s Image Resizer (`parseDimension`, `processImage` with
//! `calculateDimensions`, `resolveFormat`) answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus, with each
//! function as `main` has it: texts from a blank to `0x10`, `1e21` and
//! `Infinity`, and the three modes over ten image shapes and nine sizes.

use logic_image_resize::{Mode, ORIGINAL, layout, parse_dimension, resolve_format};
use serde::Deserialize;

#[derive(Deserialize)]
struct DimensionRow {
    text: String,
    value: Option<f64>,
}

#[derive(Deserialize)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
struct Canvas {
    width: u32,
    height: u32,
}

#[derive(Deserialize)]
struct Dimensions {
    canvas: Canvas,
    source: Rect,
}

#[derive(Deserialize)]
struct LayoutRow {
    mode: String,
    source: (u32, u32),
    width: Option<f64>,
    height: Option<f64>,
    ok: Option<Dimensions>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct FormatRow {
    choice: String,
    #[serde(rename = "type")]
    file_type: String,
    encodable: Vec<String>,
    result: String,
}

#[derive(Deserialize)]
struct Corpus {
    dimensions: Vec<DimensionRow>,
    layouts: Vec<LayoutRow>,
    formats: Vec<FormatRow>,
}

#[test]
fn a_size_box_is_read_as_javascript_reads_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.dimensions.len() > 50);
    for case in corpus.dimensions {
        assert_eq!(parse_dimension(&case.text), case.value, "{:?}", case.text);
    }
}

#[test]
fn the_canvas_and_the_part_drawn_are_main_s_to_the_last_bit() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.layouts.len() > 1500);
    let mut errors = 0;
    for case in corpus.layouts {
        let mode = Mode::from_value(&case.mode).unwrap();
        let ours = layout(mode, case.source, case.width, case.height);
        let what = format!(
            "{} {:?} {:?} {:?}",
            case.mode, case.source, case.width, case.height
        );
        match (case.ok, case.error) {
            (Some(theirs), None) => {
                let ours = ours.unwrap_or_else(|why| panic!("{what}: {why}"));
                assert_eq!(
                    ours.canvas,
                    (theirs.canvas.width, theirs.canvas.height),
                    "{what}"
                );
                let (a, b) = (ours.source, theirs.source);
                for (ours, theirs) in [
                    (a.x, b.x),
                    (a.y, b.y),
                    (a.width, b.width),
                    (a.height, b.height),
                ] {
                    assert_eq!(ours.to_bits(), theirs.to_bits(), "{what}");
                }
            }
            (None, Some(message)) => {
                errors += 1;
                assert_eq!(ours.map(|_| ()), Err(message.as_str()), "{what}");
            }
            _ => panic!("{what}: a row says both or neither"),
        }
    }
    assert!(errors > 0, "the corpus holds a box main refuses");
}

#[test]
fn the_format_is_main_s_resolve_format() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.formats.len() > 300);
    for case in corpus.formats {
        let writable: Vec<&str> = case.encodable.iter().map(String::as_str).collect();
        assert_eq!(
            resolve_format(&case.choice, &case.file_type, &writable),
            case.result,
            "{} for a {:?} file, writing {:?}",
            case.choice,
            case.file_type,
            case.encodable
        );
    }
    assert_eq!(ORIGINAL, "original");
}
