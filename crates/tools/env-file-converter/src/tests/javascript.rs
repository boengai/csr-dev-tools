//! The differential test: each mode against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `.env` code and its `parsers` and `json-tools` wasm packages. The corpus
//! covers quoting, `export` and inline comments, values with `=` in them,
//! repeated and invalid keys, keys JavaScript orders first, every kind of line
//! `.env` warns of, JSON and YAML of every scalar type, nested values, blank
//! sources and what is not JSON or YAML. Where the Tool answers otherwise on
//! purpose (#747), the case is in `tests/javascript/differences.json` and
//! `differences.rs` holds it to the answer stated there.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
pub(super) struct Case {
    pub(super) mode: String,
    pub(super) input: String,
    /// `main` does not convert a blank source: its codec shell shows the empty state.
    #[serde(default)]
    pub(super) blank: bool,
    /// What `main` answered, and whether it converted.
    pub(super) ok: Option<bool>,
    pub(super) text: Option<String>,
    /// The one notice `main` shows beside the output, if it shows one.
    pub(super) notice: Option<String>,
}

pub(super) fn corpus() -> Vec<Case> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(cases.len() > 2300, "the corpus lost its cases");
    cases
}

pub(super) fn mode(key: &str) -> &'static NotedMode {
    MODES.iter().find(|mode| mode.key == key).unwrap()
}

/// What `main` does differently from this Tool, on purpose:
///
/// - a key `__proto__`, which `main`'s plain object drops from the `.env` it
///   reads, and this Tool keeps, since a dropped key is lost data;
/// - a YAML mapping with a value nested 127 levels deep, which `main` names by
///   its key and this Tool refuses without one (the JSON parser stops at 128);
/// - a number JSON writes out of the range of a double, which JavaScript reads as
///   `Infinity` and `serde_json` refuses.
pub(super) fn differs_on_purpose(case: &Case) -> bool {
    let proto = matches!(case.mode.as_str(), "env-to-json" | "env-to-yaml")
        && logic_env::parse_env(&case.input)
            .is_ok_and(|parsed| parsed.entries.iter().any(|(key, _)| key == "__proto__"));
    let range =
        case.mode == "json-to-env" && ["e999", "e309"].iter().any(|big| case.input.contains(big));
    // A YAML nested as deep as the JSON parser reads (127 levels).
    let deep = case.mode == "yaml-to-env"
        && case.input.matches('[').count() > 100
        && case
            .text
            .as_deref()
            .is_some_and(|text| text.starts_with("Value for"));
    proto || range || deep
}

/// A message that is the JavaScript engine's own, for a source that only
/// JavaScript refuses (JSON whitespace is what `JSON.parse` takes, and the
/// parser the narration asks takes more).
fn is_the_engines(text: &str) -> bool {
    text.starts_with("Unexpected ")
}

#[test]
fn every_source_converts_as_main_converts_it() {
    for case in corpus().into_iter().filter(|case| !case.blank) {
        if differs_on_purpose(&case) || super::differences::is_listed(&case) {
            continue;
        }
        let answer = (mode(&case.mode).convert)(&case.input);
        let (ok, text) = (case.ok.unwrap(), case.text.unwrap());
        let context = format!("{} of {:?}", case.mode, case.input);
        match (ok, answer) {
            (true, Ok(noted)) => {
                assert_eq!(noted.text, text, "{context}");
                assert_eq!(noted.notices.first(), case.notice.as_ref(), "{context}");
                assert!(noted.notices.len() <= 1, "{context}");
            }
            (false, Err(message)) if is_the_engines(&text) => {
                assert!(!message.is_empty(), "{context}");
            }
            (false, Err(message)) => assert_eq!(message, text, "{context}"),
            (_, answer) => panic!("{context}: main {ok}, this {answer:?}"),
        }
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
    for (key, converted, refused) in [
        ("env-to-json", 600, 0),
        ("env-to-yaml", 600, 0),
        ("json-to-env", 380, 150),
        ("yaml-to-env", 250, 230),
    ] {
        let of_mode = || corpus.iter().filter(|case| case.mode == key);
        assert!(
            of_mode().filter(|case| case.ok == Some(true)).count() >= converted,
            "{key}"
        );
        assert!(
            of_mode().filter(|case| case.ok == Some(false)).count() >= refused,
            "{key}"
        );
        assert!(of_mode().filter(|case| case.blank).count() >= 3, "{key}");
    }
    let notices = |key| {
        corpus
            .iter()
            .filter(|case| case.mode == key && case.notice.is_some())
            .count()
    };
    assert!(notices("env-to-json") > 200 && notices("env-to-yaml") > 200);
    let errors: Vec<_> = corpus
        .iter()
        .filter_map(|case| case.text.as_deref().filter(|_| case.ok == Some(false)))
        .collect();
    for kind in [
        "Invalid JSON: ",
        "Invalid JSON: recursion limit exceeded",
        "Invalid YAML: ",
        "Invalid YAML: Nesting is too deep",
        "Input must be a JSON object",
        "Input must be a YAML mapping",
        "Value for \"",
    ] {
        assert!(errors.iter().any(|error| error.starts_with(kind)), "{kind}");
    }
    let warnings: Vec<_> = corpus
        .iter()
        .filter_map(|case| case.notice.as_deref())
        .collect();
    for kind in ["malformed (no = sign)", "empty key", "; Line "] {
        assert!(
            warnings.iter().any(|notice| notice.contains(kind)),
            "{kind}"
        );
    }
}
