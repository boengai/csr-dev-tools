//! The differential test: the radii's CSS against what `main`'s
//! `src/utils/border-radius.ts` answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. It covers every pattern of equal
//! and different radii among four corners, symmetric and asymmetric, NaN, minus
//! zero and numbers that JavaScript writes with an exponent. A number is text
//! in the corpus, as `String` writes it, since JSON has no NaN or Infinity.

use logic_aspect_ratio::to_number;
use logic_border_radius::{Axis, BorderRadius, Corner};
use serde::Deserialize;

#[derive(Deserialize)]
struct Radii {
    asymmetric: bool,
    h: [String; 4],
    v: [String; 4],
    value: String,
}

#[derive(Deserialize)]
struct Box {
    input: String,
    value: String,
}

#[derive(Deserialize)]
struct Corpus {
    boxes: Vec<Box>,
    radii: Vec<Radii>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

fn numbers(texts: &[String; 4]) -> [f64; 4] {
    [0, 1, 2, 3].map(|i| to_number(&texts[i]))
}

#[test]
fn the_radii_are_written_as_main_writes_them() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.radii.len() > 3000, "the corpus lost its inputs");
    let slashes = corpus
        .radii
        .iter()
        .filter(|case| case.value.contains(" / "))
        .count();
    assert!(slashes > 1000, "{slashes} with a slash");
    for case in corpus.radii {
        let radius = BorderRadius::new(case.asymmetric, numbers(&case.h), numbers(&case.v));
        assert_eq!(
            radius.declaration(),
            case.value,
            "{:?} {:?}",
            case.h,
            case.v
        );
        // The preview's value is what the component cuts from it, as it does.
        let value = case
            .value
            .replacen("border-radius: ", "", 1)
            .replacen(';', "", 1);
        assert_eq!(radius.css(), value, "{:?} {:?}", case.h, case.v);
    }
}

#[test]
fn a_box_takes_text_as_main_takes_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.boxes.len() > 400, "the corpus lost its inputs");
    for case in corpus.boxes {
        for corner in Corner::ALL {
            for axis in [Axis::Horizontal, Axis::Vertical] {
                let mut radius = BorderRadius::default();
                radius.set(corner, axis, &case.input);
                assert_eq!(
                    radius.text(corner, axis),
                    case.value,
                    "{corner:?} {axis:?} {:?}",
                    case.input
                );
            }
        }
    }
}
