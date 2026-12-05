//! The differential test: the default crop, the scaling to the file's pixels,
//! the clamp, the download name and the output type against what `main`'s Image
//! Cropper (`utils/crop.ts`, `ImageCropper.tsx`) answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus, with
//! each function as `main` has it. It covers every preset on sizes from 0 to
//! 8191, crops with fractions, halves of a pixel, regions that start outside the
//! image, and names with no extension or a trailing dot.

use logic_image_crop::{
    Rect, Region, clamp_region, default_crop, download_name, output_format, scale_to_natural,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Box4 {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
struct Whole {
    x: i64,
    y: i64,
    width: i64,
    height: i64,
}

impl Box4 {
    fn rect(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
}

impl Whole {
    fn region(&self) -> Region {
        Region {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(Deserialize)]
struct Default {
    width: u32,
    height: u32,
    ratio: Option<f64>,
    crop: Box4,
}

#[derive(Deserialize)]
struct Scale {
    crop: Box4,
    display: (u32, u32),
    natural: (u32, u32),
    scaled: Whole,
    clamped: Whole,
}

#[derive(Deserialize)]
struct Clamp {
    region: Whole,
    max: (u32, u32),
    clamped: Whole,
}

#[derive(Deserialize)]
struct Name {
    name: String,
    download: String,
}

#[derive(Deserialize)]
struct Output {
    #[serde(rename = "type")]
    kind: String,
    output: String,
}

#[derive(Deserialize)]
struct Corpus {
    defaults: Vec<Default>,
    scales: Vec<Scale>,
    clamps: Vec<Clamp>,
    files: Vec<Name>,
    outputs: Vec<Output>,
}

#[test]
fn the_default_crop_is_worked_out_as_javascript_works_it_out() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.defaults.len() > 2000);
    for case in corpus.defaults {
        assert_eq!(
            default_crop(case.width, case.height, case.ratio),
            case.crop.rect(),
            "{}x{} at {:?}",
            case.width,
            case.height,
            case.ratio
        );
    }
}

#[test]
fn a_crop_is_scaled_and_clamped_as_javascript_does() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.scales.len() >= 1500);
    for case in corpus.scales {
        let scaled = scale_to_natural(case.crop.rect(), case.display, case.natural);
        assert_eq!(
            scaled,
            case.scaled.region(),
            "{:?} from {:?} to {:?}",
            case.crop.rect(),
            case.display,
            case.natural
        );
        assert_eq!(
            clamp_region(scaled, case.natural.0, case.natural.1),
            case.clamped.region()
        );
    }
}

#[test]
fn a_region_is_clamped_as_javascript_does() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.clamps.len() >= 1500);
    for case in corpus.clamps {
        assert_eq!(
            clamp_region(case.region.region(), case.max.0, case.max.1),
            case.clamped.region(),
            "{:?} in {:?}",
            case.region.region(),
            case.max
        );
    }
}

#[test]
fn the_download_is_named_as_javascript_names_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.files.len() > 20);
    for case in corpus.files {
        assert_eq!(download_name(&case.name), case.download, "{:?}", case.name);
    }
}

#[test]
fn the_output_type_is_the_files_or_png() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    for case in corpus.outputs {
        assert_eq!(output_format(&case.kind), case.output, "{:?}", case.kind);
    }
}
