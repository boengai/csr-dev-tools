//! The differential test: the Tool against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `json-tools` wasm package. The corpus holds every case of `main`'s spec and
//! its journeys under each of the four option pairs, objects whose arrays hold
//! objects that differ, mixed and nested arrays, empty objects and arrays, keys
//! that are Unicode, numeric, empty, written twice, `__proto__` or named like
//! `Object`'s own, roots that are not objects, whitespace JSON allows and
//! whitespace it does not, sources that do not parse, sources that are blank,
//! root names of every kind, values nested up to 1,000 levels, and wide ones.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    source: String,
    root_name: String,
    use_interface: bool,
    optional_props: bool,
    /// `main`'s shell shows the empty state, not a conversion.
    blank: bool,
    /// What `main` answered, and whether it converted.
    ok: Option<bool>,
    text: Option<String>,
}

fn corpus() -> Vec<Case> {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(cases.len() > 1100, "the corpus lost its cases");
    cases
}

/// What the row holds after the controls are set as the case sets them.
fn chosen(case: &Case) -> String {
    Picked::encode(&case.root_name, &[case.use_interface, case.optional_props])
}

#[test]
fn every_source_converts_as_main_converts_it() {
    for case in corpus().into_iter().filter(|case| !case.blank) {
        let chosen = chosen(&case);
        let answer = convert(&case.source, Picked::of(&chosen));
        let (ok, text) = (case.ok.unwrap(), case.text.unwrap());
        let context = format!("{:?} as {chosen:?}", case.source);
        match (ok, answer) {
            (true, Ok(types)) => assert_eq!(types, text, "{context}"),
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
            trim_js(&case.source).is_empty(),
            case.blank,
            "{:?}",
            case.source
        );
    }
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let corpus = corpus();
    let count = |keep: fn(&Case) -> bool| corpus.iter().filter(|case| keep(case)).count();
    assert!(count(|case| case.ok == Some(true)) > 1000);
    assert!(count(|case| case.ok == Some(false)) > 90);
    assert!(count(|case| case.blank) >= 8);
    for (use_interface, optional) in [(true, false), (true, true), (false, false), (false, true)] {
        assert!(
            corpus.iter().any(|case| case.use_interface == use_interface
                && case.optional_props == optional
                && case.ok == Some(true)),
            "{use_interface} {optional}"
        );
    }
    let errors: Vec<_> = corpus
        .iter()
        .filter_map(|case| case.text.as_deref().filter(|_| case.ok == Some(false)))
        .collect();
    for kind in [
        "Invalid JSON: expected value",
        "Invalid JSON: trailing characters",
        "Invalid JSON: EOF while parsing",
        "Invalid JSON: key must be a string",
        "Invalid JSON: recursion limit exceeded",
        "Invalid JSON: number out of range",
        "Unable to generate TypeScript from this JSON",
    ] {
        assert!(errors.iter().any(|error| error.starts_with(kind)), "{kind}");
    }
    let types: Vec<_> = corpus
        .iter()
        .filter_map(|case| case.text.as_deref().filter(|_| case.ok == Some(true)))
        .collect();
    for kind in [
        "interface Root {",
        "type Root = {",
        "extends Record<string, unknown> {}",
        "type Root = Record<string, unknown>",
        "Array<unknown>",
        "Array<number | string",
        "  value: ",
        "?: ",
        "__proto__: ",
        "interface ApiResponse",
    ] {
        assert!(types.iter().any(|types| types.contains(kind)), "{kind}");
    }
}
