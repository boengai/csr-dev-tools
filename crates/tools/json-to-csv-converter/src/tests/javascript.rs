//! The differential test: each mode against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `csv` and `json-tools` wasm packages. The corpus covers nested objects and
//! arrays, quotes, newlines and commas in cells, Unicode, a byte order mark,
//! empty and blank sources, ragged rows, a repeated header, numbers written
//! each way, keys that flatten to one name, and what is not JSON or CSV.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
struct Case {
    mode: String,
    input: String,
    /// `main` does not convert a blank source: its codec shell shows the empty state.
    #[serde(default)]
    blank: bool,
    /// What `main` answered, and whether it converted.
    ok: Option<bool>,
    text: Option<String>,
}

fn corpus() -> Vec<Case> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(cases.len() > 1500, "the corpus lost its cases");
    cases
}

fn mode(key: &str) -> &'static CodecMode {
    MODES.iter().find(|mode| mode.key == key).unwrap()
}

#[test]
fn every_source_converts_as_main_converts_it() {
    for case in corpus().into_iter().filter(|case| !case.blank) {
        let answer = (mode(&case.mode).convert)(&case.input);
        let (ok, text) = (case.ok.unwrap(), case.text.unwrap());
        assert_eq!(
            answer,
            if ok { Ok(text) } else { Err(text) },
            "{} of {:?}",
            case.mode,
            case.input
        );
    }
}

/// The shell runs no conversion on a source that is blank to JavaScript's `trim`.
#[test]
fn every_blank_source_is_blank_to_the_shell() {
    for case in corpus() {
        assert_eq!(
            trim_js(&case.input).is_empty(),
            case.blank,
            "{:?}",
            case.input
        );
    }
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let corpus = corpus();
    for key in ["json-to-csv", "csv-to-json"] {
        let of_mode = || corpus.iter().filter(|case| case.mode == key);
        assert!(
            of_mode().filter(|case| case.ok == Some(true)).count() > 400,
            "{key}"
        );
        assert!(
            of_mode().filter(|case| case.ok == Some(false)).count() > 150,
            "{key}"
        );
        assert!(of_mode().filter(|case| case.blank).count() >= 5, "{key}");
    }
    let errors: Vec<_> = corpus
        .iter()
        .filter_map(|case| case.text.as_deref().filter(|_| case.ok == Some(false)))
        .collect();
    for kind in [
        "Invalid JSON: ",
        "Invalid CSV: Unterminated quoted field",
        "Duplicate CSV header ",
        "Key \"",
        "JSON must be an array of objects",
        "All array items must be objects",
        "JSON array must contain at least one object",
    ] {
        assert!(errors.iter().any(|error| error.starts_with(kind)), "{kind}");
    }
}
