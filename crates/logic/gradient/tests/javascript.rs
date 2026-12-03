//! The differential test: the gradient's CSS against what `main`'s
//! `src/utils/gradient.ts` answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. It covers every stop count from
//! none to seven, ties and unsorted stops, positions and angles outside their
//! sliders, minus zero, infinities and numbers that JavaScript writes with an
//! exponent. A number is text in the corpus, as `String` writes it, since JSON
//! has no NaN or Infinity.

use logic_aspect_ratio::to_number;
use logic_gradient::{Gradient, GradientType, PALETTE, Stop, gradient_css};
use serde::Deserialize;

#[derive(Deserialize)]
struct CorpusStop {
    color: String,
    position: String,
}

#[derive(Deserialize)]
struct Case {
    #[serde(rename = "type")]
    kind: String,
    angle: String,
    stops: Vec<CorpusStop>,
    value: String,
}

#[derive(Deserialize)]
struct Box {
    input: String,
    angle: String,
    first: String,
    second: String,
}

#[derive(Deserialize)]
struct Corpus {
    boxes: Vec<Box>,
    cases: Vec<Case>,
    palette: Vec<String>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

#[test]
fn the_gradient_is_written_as_main_writes_it() {
    let corpus = serde_json::from_str::<Corpus>(CORPUS).unwrap();
    assert!(corpus.cases.len() > 3000, "the corpus lost its inputs");
    let radial = corpus.cases.iter().filter(|c| c.kind == "radial").count();
    assert!(radial > 1000, "{radial} radial");
    let empty = corpus.cases.iter().filter(|c| c.stops.is_empty()).count();
    assert!(empty > 100, "{empty} with no stops");
    for case in corpus.cases {
        let kind = GradientType::from_value(&case.kind).unwrap();
        let stops: Vec<Stop> = (0..)
            .zip(&case.stops)
            .map(|(id, stop)| Stop {
                id,
                color: stop.color.clone(),
                position: to_number(&stop.position),
            })
            .collect();
        let angle = to_number(&case.angle);
        assert_eq!(
            gradient_css(kind, angle, &stops),
            case.value,
            "{} {angle} {:?}",
            case.kind,
            stops
        );
    }
}

#[test]
fn a_box_takes_text_as_main_takes_it() {
    let corpus = serde_json::from_str::<Corpus>(CORPUS).unwrap();
    assert!(corpus.boxes.len() > 400, "the corpus lost its inputs");
    for case in corpus.boxes {
        let mut gradient = Gradient::default();
        gradient.set_angle(&case.input);
        assert_eq!(gradient.angle_text(), case.angle, "angle {:?}", case.input);
        gradient.set_position(0, &case.input);
        assert_eq!(
            gradient.position_text(0),
            case.first,
            "first {:?}",
            case.input
        );
        gradient.set_position(1, &case.input);
        assert_eq!(
            gradient.position_text(1),
            case.second,
            "second {:?}",
            case.input
        );
    }
}

#[test]
fn the_palette_is_the_one_in_main_s_component() {
    assert_eq!(
        serde_json::from_str::<Corpus>(CORPUS).unwrap().palette,
        PALETTE
    );
}
