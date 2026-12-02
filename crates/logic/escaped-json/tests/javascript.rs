//! The differential test for the conversions: each function against what
//! `main`'s `src/utils/escaped-json.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where `JSON.parse` and `JSON.stringify` differ from `serde_json`:
//! number spellings, the order of an object's keys, whitespace, escapes,
//! non-ASCII and emoji, lone surrogates, depth, and what is not JSON.

#![cfg(test)]

use logic_escaped_json::{parse_stringified_json, stringify_json};
use serde::Deserialize;

#[derive(Deserialize)]
struct Stringify {
    input: String,
    double: bool,
    /// What `main` answered; `None` where it threw.
    expected: Option<String>,
}

#[derive(Deserialize)]
struct Parse {
    input: String,
    /// What the Tool is held to; `None` where it gives an error.
    expected: Option<String>,
    /// What `main` answered where the Tool cannot answer the same, and why.
    main: Option<String>,
    kind: Option<String>,
}

#[derive(Deserialize)]
struct Corpus {
    stringify: Vec<Stringify>,
    parse: Vec<Parse>,
}

fn corpus() -> Corpus {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(
        corpus.stringify.len() > 1500 && corpus.parse.len() > 2000,
        "the corpus lost its cases"
    );
    corpus
}

#[test]
fn every_text_is_stringified_as_main_stringifies_it() {
    for case in corpus().stringify {
        assert_eq!(
            stringify_json(&case.input, case.double).ok(),
            case.expected,
            "double {} of {:?}",
            case.double,
            case.input
        );
    }
}

#[test]
fn every_string_is_parsed_as_main_parses_it() {
    for case in corpus().parse {
        assert_eq!(
            parse_stringified_json(&case.input).ok(),
            case.expected,
            "{:?}",
            case.input
        );
    }
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let corpus = corpus();
    let thrown = corpus
        .stringify
        .iter()
        .filter(|case| case.expected.is_none())
        .count();
    assert!(thrown > 300 && corpus.stringify.len() - thrown > 1000);
    let parsed = corpus
        .parse
        .iter()
        .filter(|case| case.expected.is_some())
        .count();
    assert!(parsed > 500 && corpus.parse.len() - parsed > 1000);
    assert!(
        corpus
            .stringify
            .iter()
            .any(|case| case.double && case.expected.is_some())
    );
    assert!(
        corpus
            .stringify
            .iter()
            .any(|case| case.input.contains('\u{fffd}'))
    );
    assert!(
        corpus
            .stringify
            .iter()
            .any(|case| case.input.contains('😀'))
    );
    assert!(corpus.parse.iter().any(|case| {
        case.expected
            .as_deref()
            .is_some_and(|out| out.contains("e+21"))
    }));
    // A pair that is half an escape of the string and half one of the JSON inside it is joined, as `main` joins it.
    assert!(corpus.parse.iter().any(|case| {
        case.kind.is_none()
            && case.input.contains("\\ud83d")
            && case.input.contains("\\ude00")
            && case
                .expected
                .as_deref()
                .is_some_and(|out| out.contains('😀'))
    }));
}

/// Where the Tool answers what `main` does not, and why (`corpus.mjs`):
///
/// - `surrogate`: the text holds a `\ud800` with no partner, which `main`
///   holds as it is and writes back as `\ud800`; a Rust `String` cannot hold
///   it, so the Tool has the U+FFFD that the page shows for it.
/// - `depth`: the value is 128 or more levels deep, which the Tool does not
///   build; `main` writes it.
/// - `range`: a number past what a double holds, which `main` writes as `null`
///   and the Tool does not read.
#[test]
fn the_tool_parts_from_main_for_a_lone_surrogate_a_depth_and_a_number_out_of_range() {
    let (mut surrogates, mut depths, mut ranges) = (0, 0, 0);
    for case in corpus().parse {
        let Some(kind) = case.kind.as_deref() else {
            continue;
        };
        let main = case.main.as_deref();
        assert_ne!(main, case.expected.as_deref(), "{:?}", case.input);
        match kind {
            "surrogate" => {
                assert!(main.is_some_and(|text| text.contains("\\ud")));
                surrogates += 1;
            }
            "depth" => depths += 1,
            "range" => {
                assert!(main.is_some_and(|text| text.contains("null")));
                ranges += 1;
            }
            other => panic!("a kind the corpus does not have: {other}"),
        }
    }
    assert!(
        surrogates > 20 && depths > 0 && ranges > 3,
        "{surrogates} {depths} {ranges}"
    );
}
