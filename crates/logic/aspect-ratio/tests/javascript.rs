//! The differential test for the arithmetic: each function against what
//! `main`'s `src/utils/aspect-ratio.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where JavaScript's `Number`, `Math.round` and `toString` and Rust's
//! differ: what a box may hold, halves, and numbers past 1e21 or past what a
//! float holds. A number is written as text in the corpus, as `String` writes it.

use logic_aspect_ratio::{
    Dimension, Input, Source, calculate_dimension, parse_ratio, round, simplify_ratio, solve,
    to_js_string, to_number,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Number {
    input: String,
    value: String,
    #[serde(rename = "negativeZero")]
    negative_zero: bool,
}

#[derive(Deserialize)]
struct Round {
    input: String,
    value: String,
}

#[derive(Deserialize)]
struct Side {
    w: String,
    h: String,
}

#[derive(Deserialize)]
struct Parsed {
    input: String,
    parsed: Option<Side>,
}

#[derive(Deserialize)]
struct Simplified {
    w: String,
    h: String,
    value: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Dimensioned {
    known: String,
    w: String,
    h: String,
    #[serde(rename = "solveFor")]
    solve_for: String,
    value: String,
}

#[derive(Deserialize)]
struct Solved {
    source: String,
    width: String,
    height: String,
    ratio: String,
    locked: Option<String>,
    #[serde(rename = "lastEdited")]
    last_edited: String,
    value: Option<Out>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Out {
    width: String,
    height: String,
    ratio: String,
}

#[derive(Deserialize)]
struct Corpus {
    numbers: Vec<Number>,
    rounds: Vec<Round>,
    ratios: Vec<Parsed>,
    simplified: Vec<Simplified>,
    dimensions: Vec<Dimensioned>,
    solves: Vec<Solved>,
}

/// The corpus names a side `width` or `height`.
fn side(name: &str) -> Dimension {
    match name {
        "width" => Dimension::Width,
        _ => Dimension::Height,
    }
}

#[test]
fn every_text_is_a_number_as_javascript_reads_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.numbers.len() > 1500, "the corpus lost its inputs");
    for answer in corpus.numbers {
        let read = to_number(&answer.input);
        let input = &answer.input;
        assert_eq!(to_js_string(read), answer.value, "{input:?}");
        assert_eq!(
            read == 0.0 && read.is_sign_negative(),
            answer.negative_zero,
            "{input:?}"
        );
    }
}

#[test]
fn every_number_rounds_and_is_written_as_javascript_does() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.rounds.len() > 300, "the corpus lost its inputs");
    for answer in corpus.rounds {
        let input = &answer.input;
        assert_eq!(
            to_js_string(round(to_number(input))),
            answer.value,
            "{input:?}"
        );
    }
}

#[test]
fn every_ratio_is_read_as_javascript_reads_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.ratios.len() > 100, "the corpus lost its inputs");
    for answer in corpus.ratios {
        let input = &answer.input;
        let parsed = parse_ratio(input).map(|ratio| (to_js_string(ratio.w), to_js_string(ratio.h)));
        let expected = answer.parsed.map(|side| (side.w, side.h));
        assert_eq!(parsed, expected, "{input:?}");
    }
}

#[test]
fn every_pair_simplifies_or_fails_as_javascript_does() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.simplified.len() > 400, "the corpus lost its pairs");
    for answer in corpus.simplified {
        let (w, h) = (to_number(&answer.w), to_number(&answer.h));
        let given = simplify_ratio(w, h);
        match (given, answer.value, answer.error) {
            (Ok(given), Some(expected), None) => {
                assert_eq!(given, expected, "{} {}", answer.w, answer.h);
            }
            (Err(given), None, Some(expected)) => {
                assert_eq!(given.message(), expected, "{} {}", answer.w, answer.h);
            }
            (given, value, error) => panic!(
                "{} {}: got {given:?}, JavaScript gave {value:?} or threw {error:?}",
                answer.w, answer.h
            ),
        }
    }
}

#[test]
fn every_dimension_is_calculated_as_javascript_calculates_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.dimensions.len() > 1000, "the corpus lost its inputs");
    for answer in corpus.dimensions {
        let value = calculate_dimension(
            to_number(&answer.known),
            to_number(&answer.w),
            to_number(&answer.h),
            side(&answer.solve_for),
        );
        assert_eq!(
            to_js_string(value),
            answer.value,
            "{} {}:{} {}",
            answer.known,
            answer.w,
            answer.h,
            answer.solve_for
        );
    }
}

#[test]
fn every_solve_gives_what_javascript_gives() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.solves.len() > 3000, "the corpus lost its solves");
    for answer in corpus.solves {
        let input = Input {
            source: match answer.source.as_str() {
                "width" => Source::Width,
                "height" => Source::Height,
                _ => Source::Ratio,
            },
            width: answer.width.clone(),
            height: answer.height.clone(),
            ratio: answer.ratio.clone(),
            locked: answer.locked.as_deref().map(side),
            last_edited: side(&answer.last_edited),
        };
        let given = solve(&input);
        let which = (&answer.source, &answer.width, &answer.height, &answer.ratio);
        match (given, answer.value, answer.error) {
            (Ok(given), Some(expected), None) => {
                assert_eq!(
                    (given.width, given.height, given.ratio),
                    (expected.width, expected.height, expected.ratio),
                    "{which:?} lock {:?} last {}",
                    answer.locked,
                    answer.last_edited
                );
            }
            (Err(given), None, Some(expected)) => assert_eq!(
                given.message(),
                expected,
                "{which:?} lock {:?} last {}",
                answer.locked,
                answer.last_edited
            ),
            (given, value, error) => panic!(
                "{which:?}: got {given:?}, JavaScript gave {:?} or threw {error:?}",
                value.map(|out| (out.width, out.height, out.ratio))
            ),
        }
    }
}
