//! The differential test: each mode against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `markdown` wasm package. The corpus covers headings, lists (nested and
//! ordered), links and images (titles, relative URLs, `javascript:` and
//! `data:` URLs), code spans and blocks, tables, blockquotes, inline HTML,
//! entities, the escaping of Markdown characters, whitespace, Unicode, the XSS
//! payloads of both directions in each context, mixtures of every piece, and
//! inputs of a few hundred levels and tens of thousands of characters.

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
    /// What `main` answered.
    text: Option<String>,
}

fn corpus() -> Vec<Case> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(cases.len() > 3000, "the corpus lost its cases");
    cases
}

fn mode(key: &str) -> &'static CodecMode {
    MODES.iter().find(|mode| mode.key == key).unwrap()
}

#[test]
fn every_source_converts_as_main_converts_it() {
    for case in corpus().into_iter().filter(|case| !case.blank) {
        let answer = (mode(&case.mode).convert)(&case.input);
        assert_eq!(
            answer,
            Ok(case.text.unwrap()),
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
fn the_corpus_holds_each_kind_of_input() {
    let corpus = corpus();
    for key in ["html-to-markdown", "markdown-to-html"] {
        let of_mode = || corpus.iter().filter(|case| case.mode == key);
        assert!(of_mode().filter(|case| !case.blank).count() > 1200, "{key}");
        assert!(of_mode().filter(|case| case.blank).count() >= 2, "{key}");
    }
    let inputs: Vec<_> = corpus.iter().map(|case| case.input.as_str()).collect();
    for part in [
        "javascript:alert(1)",
        "<svg onload=alert(1)>",
        "<script>",
        "onerror",
        "<table>",
        "```",
        "![",
        "&#x41;",
        "<ol start=\"3\">",
        "- [x]",
        "\u{1F389}",
    ] {
        assert!(inputs.iter().any(|input| input.contains(part)), "{part}");
    }
    assert!(inputs.iter().any(|input| input.len() > 10_000));
}
