//! The differential test for the conversions: each function, in each format
//! and direction, against what `main`'s `src/utils/string-escape.ts` answered
//! in Node, over `javascript/corpus.json`. `javascript/corpus.mjs` writes the
//! corpus. It covers where JavaScript's regular expressions, `JSON.stringify`,
//! `JSON.parse`, `encodeURIComponent` and `decodeURIComponent` differ from
//! Rust's strings: control characters, backslashes, code points past U+FFFF,
//! surrogates, escapes that are not valid, and the entities a format reads.

#![cfg(test)]

use logic_string_escape::{Format, escape, unescape};
use serde::Deserialize;

#[derive(Deserialize)]
struct Case {
    direction: String,
    format: String,
    /// The text the Tool is handed: a lone surrogate is already U+FFFD.
    input: String,
    /// What `main` answered that text; `None` where it threw.
    expected: Option<String>,
    /// What `main` answered the text with its lone surrogates, where that
    /// text had any and `main` did not throw.
    raw: Option<String>,
    /// Whether it threw instead.
    #[serde(default, rename = "rawThrows")]
    raw_throws: bool,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

fn format_of(name: &str) -> Format {
    match name {
        "html" => Format::Html,
        "javascript" => Format::JavaScript,
        "json" => Format::Json,
        "url" => Format::Url,
        "xml" => Format::Xml,
        other => panic!("a format the Tool does not have: {other}"),
    }
}

fn corpus() -> Vec<Case> {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 7_000, "the corpus lost its cases");
    corpus.cases
}

/// What the Tool answers, `None` where it gives an error.
fn answer(case: &Case) -> Option<String> {
    let format = format_of(&case.format);
    match case.direction.as_str() {
        "escape" => Some(escape(&case.input, format)),
        "unescape" => unescape(&case.input, format).ok(),
        other => panic!("a direction the Tool does not have: {other}"),
    }
}

#[test]
fn every_text_is_converted_as_javascript_converts_it() {
    for case in corpus() {
        assert_eq!(
            answer(&case),
            case.expected,
            "{} {} of {:?}",
            case.format,
            case.direction,
            case.input
        );
    }
}

#[test]
fn the_corpus_holds_each_format_each_direction_and_each_kind_of_answer() {
    let cases = corpus();
    for format in ["html", "javascript", "json", "url", "xml"] {
        for direction in ["escape", "unescape"] {
            let of_kind = |case: &&Case| case.format == format && case.direction == direction;
            assert!(
                cases.iter().filter(of_kind).count() > 100,
                "{format} {direction}"
            );
        }
    }
    let errors = |format: &'static str| {
        cases
            .iter()
            .filter(move |case| case.format == format && case.expected.is_none())
    };
    // Only JSON and URL throw, and a text is cut off from the page's U+FFFD.
    assert!(errors("json").count() > 100 && errors("url").count() > 100);
    assert_eq!(
        errors("html").count() + errors("xml").count() + errors("javascript").count(),
        0
    );
    assert!(
        cases
            .iter()
            .any(|case| case.input.contains('\u{fffd}') && (case.raw.is_some() || case.raw_throws))
    );
    assert!(cases.iter().any(|case| case.input.contains('😀')));
}

/// What `main` answers a lone surrogate as it is, and what it answers the
/// U+FFFD the Tool is handed in its place, are the same, but for three cases
/// where JavaScript knows the surrogate: `encodeURIComponent` throws on it,
/// `JSON.stringify` writes it as `\ud800`, and unescaping JavaScript can
/// drop the backslash between a high and a low one (`<high>\<low>`), which
/// then make a character. The Tool answers for the U+FFFD each became
/// (`%EF%BF%BD`, U+FFFD itself, two U+FFFD): what it does that `main` does not.
#[test]
fn a_lone_surrogate_is_where_main_knows_it_for_a_url_or_json_and_nowhere_else() {
    let (mut urls, mut jsons, mut joined) = (0, 0, 0);
    for case in corpus() {
        if case.raw.is_none() && !case.raw_throws || case.raw == case.expected {
            continue;
        }
        let raw = case.raw;
        match (case.direction.as_str(), case.format.as_str(), raw) {
            ("escape", "url", None) => urls += 1,
            ("escape", "json", Some(json)) if json.contains("\\ud") => jsons += 1,
            ("unescape", "javascript", Some(_)) => joined += 1,
            other => panic!("{other:?} of {:?}", case.input),
        }
    }
    assert!(
        urls > 5 && jsons > 5 && joined > 0,
        "the corpus lost its lone surrogates: {urls} {jsons} {joined}"
    );
}
