//! The differential test for the arithmetic: each function against what
//! `main`'s `src/utils/unit.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where JavaScript's `Number`, `toFixed(6)` and `toString` and Rust's
//! differ: what a box may hold, a half at the 6th place, and numbers past 1e21.
//! A number is written as text in the corpus, as `String` writes it.

use logic_px_to_rem::{Input, Side, Source, px_to_rem, rem_to_px, solve, to_js_string, to_number};
use serde::Deserialize;

#[derive(Deserialize)]
struct Conversion {
    value: String,
    base: String,
    rem: String,
    px: String,
    #[serde(rename = "remNegative")]
    rem_negative: bool,
    #[serde(rename = "pxNegative")]
    px_negative: bool,
}

#[derive(Deserialize)]
struct Out {
    px: String,
    rem: String,
    base: String,
}

#[derive(Deserialize)]
struct Solved {
    source: String,
    px: String,
    rem: String,
    base: String,
    #[serde(rename = "lastEdited")]
    last_edited: String,
    value: Option<Out>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Corpus {
    conversions: Vec<Conversion>,
    solves: Vec<Solved>,
}

#[test]
fn every_conversion_is_rounded_and_written_as_javascript_does() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(
        corpus.conversions.len() > 2500,
        "the corpus lost its inputs"
    );
    for answer in corpus.conversions {
        let (value, base) = (to_number(&answer.value), to_number(&answer.base));
        let which = (&answer.value, &answer.base);
        let (rem, px) = (px_to_rem(value, base), rem_to_px(value, base));
        assert_eq!(to_js_string(rem), answer.rem, "px to rem {which:?}");
        assert_eq!(to_js_string(px), answer.px, "rem to px {which:?}");
        // The text drops the sign of a zero, so the sign is held apart.
        assert_eq!(
            rem == 0.0 && rem.is_sign_negative(),
            answer.rem_negative,
            "{which:?}"
        );
        assert_eq!(
            px == 0.0 && px.is_sign_negative(),
            answer.px_negative,
            "{which:?}"
        );
    }
}

#[test]
fn every_solve_gives_what_javascript_gives() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.solves.len() > 1500, "the corpus lost its solves");
    for answer in corpus.solves {
        let input = Input {
            source: match answer.source.as_str() {
                "px" => Source::Px,
                "rem" => Source::Rem,
                _ => Source::Base,
            },
            px: answer.px.clone(),
            rem: answer.rem.clone(),
            base: answer.base.clone(),
            last_edited: if answer.last_edited == "px" {
                Side::Px
            } else {
                Side::Rem
            },
        };
        let which = (&answer.source, &answer.px, &answer.rem, &answer.base);
        match (solve(&input), answer.value, answer.error) {
            (Ok(given), Some(expected), None) => assert_eq!(
                (given.px, given.rem, given.base),
                (expected.px, expected.rem, expected.base),
                "{which:?} last {}",
                answer.last_edited
            ),
            (Err(given), None, Some(expected)) => assert_eq!(
                given.message(),
                expected,
                "{which:?} last {}",
                answer.last_edited
            ),
            (given, value, error) => panic!(
                "{which:?}: got {given:?}, JavaScript gave {:?} or threw {error:?}",
                value.map(|out| (out.px, out.rem, out.base))
            ),
        }
    }
}
