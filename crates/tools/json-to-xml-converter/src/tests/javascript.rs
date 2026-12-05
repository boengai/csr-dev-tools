//! The differential test: each mode against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `parsers` and `json-tools` wasm packages. The corpus covers attributes,
//! text, mixed content, namespaces, CDATA, comments, processing instructions,
//! entities, repeated siblings, JSON keys that are no XML names, roots that
//! are not objects, blank sources, entity-expansion bombs, documents on each
//! side of the depth limit and far past it, and what is not JSON or XML.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
pub(super) struct Case {
    pub(super) mode: String,
    pub(super) input: String,
    /// `main` does not convert a blank source: its codec shell shows the empty state.
    #[serde(default)]
    blank: bool,
    /// What `main` answered, and whether it converted.
    ok: Option<bool>,
    text: Option<String>,
}

pub(super) fn corpus() -> Vec<Case> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(cases.len() > 2200, "the corpus lost its cases");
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
    for key in ["xml-to-json", "json-to-xml"] {
        let of_mode = || corpus.iter().filter(|case| case.mode == key);
        assert!(
            of_mode().filter(|case| case.ok == Some(true)).count() > 600,
            "{key}"
        );
        assert!(
            of_mode().filter(|case| case.ok == Some(false)).count() > 200,
            "{key}"
        );
        assert!(of_mode().filter(|case| case.blank).count() >= 3, "{key}");
    }
    let errors: Vec<_> = corpus
        .iter()
        .filter_map(|case| case.text.as_deref().filter(|_| case.ok == Some(false)))
        .collect();
    for kind in [
        "Invalid JSON: ",
        "Invalid JSON: recursion limit exceeded",
        "Invalid XML: ",
        "Invalid XML: Nesting is too deep",
        "Invalid XML: Expected element/attribute name",
    ] {
        assert!(errors.iter().any(|error| error.starts_with(kind)), "{kind}");
    }
}
