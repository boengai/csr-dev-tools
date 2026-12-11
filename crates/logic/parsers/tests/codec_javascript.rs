//! The differential test: the Protobuf Codec's logic against what `main`'s
//! `parsers` wasm answered in Node over `javascript/codec_corpus.json`.
//! `javascript/codec_corpus.mjs` writes the corpus, from the schemas and inputs
//! in `javascript/codec_cases.mjs` (written by hand, cut off at every few bytes,
//! mutated, random, and templates too big to keep, which `codec_big` builds
//! again). The expected answers are those of `main`'s wasm at `b7246b85`, for the
//! three calls the Codec makes: `encode_protobuf`, `decode_protobuf` and
//! `detect_protobuf_format`.
//!
//! A case passes when both answer with the same text, except the cases in
//! `SHADOWED_ON_MAIN`, which `main` has answered differently since #1025. The
//! cases where the two part are in `DIFFERENCES`, each with the reason, and the test fails unless
//! that list is exactly the cases that differ, so a difference cannot be added
//! or fixed unseen. An input that traps `main`'s wasm has no answer to be held
//! to, and it is listed in `DIFFERENCES`, with what this answers.

#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};

use logic_parsers::{decode_protobuf, detect_protobuf_format, encode_protobuf};
use serde::Deserialize;
use serde_json::Value;

#[path = "javascript/codec_big.rs"]
mod big;

#[derive(Deserialize)]
struct Corpus {
    schemas: BTreeMap<String, String>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    #[serde(rename = "fn")]
    function: String,
    args: Vec<Value>,
    template: Option<String>,
    n: Option<usize>,
    with: Option<Vec<Value>>,
    expected: Value,
}

/// `main`'s wasm answers a length that does not fit the input with
/// `RuntimeError: unreachable`: it reads the length as a `usize`, which is 32
/// bits on `wasm32`, and checks `position + length` against the end, which
/// wraps for a length near 2^32 and lets the slice through to panic. A string,
/// bytes or message field is read that way, whatever the wire type of its tag.
/// The logic answers a length past the end with the end of the buffer
/// (`traps.rs`), so each of these is the same error. `main` has it as #811.
const TRAPPED: &str = r#"{"error":"Unexpected end of buffer reading bytes","success":false}"#;

/// The cases where `main` has no answer to be held to, because it traps: the
/// only cases where the Codec's logic and `main` part. The test fails unless
/// this list is exactly the cases that trap, so a difference cannot be added
/// or fixed unseen.
const DIFFERENCES: &[&str] = &[
    "decode wire len huge as scalars",
    "decode wire len huge as person",
    "decode wire len huge as maps",
    "decode wire len negative as scalars",
    "decode wire len negative as person",
    "decode wire len negative as maps",
    "decode wire varint 10 bytes as scalars",
    "decode wire varint 10 bytes as person",
    "decode wire varint 10 bytes as maps",
    "decode wire varint 5 bytes as scalars",
    "decode wire varint 5 bytes as person",
    "decode wire varint 5 bytes as maps",
    "decode wire varint 5 bytes big as scalars",
    "decode wire varint 5 bytes big as person",
    "decode wire varint 5 bytes big as maps",
    "decode wire sint32 big as packed",
    "decode wire sint64 big as person",
    "decode wire sint64 min as person",
    "decode wire int64 max as person",
    "decode wire uint32 big as person",
    "decode wire uint32 over as person",
    "decode wire int32 wraps as person",
    "decode wire int32 wraps as maps",
];

/// The cases where `main` answered with the nested `Y` of `DUP` for the message
/// `Y`, which the page lists only as the top-level one. `main` fixed that in
/// #1025 (#821), after the corpus was written, so the corpus keeps the old
/// answers. The test fails unless these answer differently from the corpus, and
/// `codec_lookup.rs` holds what they answer now.
const SHADOWED_ON_MAIN: &[&str] = &[
    "encode dup names y hex",
    "decode round trip dup names y hex",
    "decode message \"Y\" in 100",
];

/// `s` as JavaScript counts it, in UTF-16 units.
fn units(s: &str) -> usize {
    s.encode_utf16().count()
}

/// FNV-1a over the UTF-16 units, as `codec_corpus.mjs` sums a long text.
fn checksum(units: &[u16]) -> u32 {
    units.iter().fold(2_166_136_261_u32, |hash, unit| {
        (hash ^ u32::from(*unit)).wrapping_mul(16_777_619)
    })
}

/// A long text as the corpus keeps it: its length, a checksum and both ends.
fn kept(text: &str) -> Value {
    if units(text) <= 2000 {
        return Value::String(text.to_owned());
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let head = String::from_utf16_lossy(&units[..160]);
    let tail = String::from_utf16_lossy(&units[units.len() - 160..]);
    serde_json::json!({ "head": head, "length": units.len(), "sum": checksum(&units), "tail": tail })
}

fn text(schemas: &BTreeMap<String, String>, arg: &Value, built: Option<&str>) -> String {
    match arg {
        Value::String(text) if text == "$" => built.unwrap_or_default().to_owned(),
        Value::String(text) => text.clone(),
        Value::Object(named) => {
            let name = named["schema"].as_str().unwrap_or_default();
            schemas[name].clone()
        }
        other => unreachable!("an argument {other}"),
    }
}

/// What the logic answers to `case`.
fn ours(corpus_schemas: &BTreeMap<String, String>, case: &Case) -> String {
    let built = case
        .template
        .as_deref()
        .map(|template| big::build(template, case.n.unwrap_or_default()));
    let args: Vec<String> = case
        .with
        .as_ref()
        .unwrap_or(&case.args)
        .iter()
        .map(|arg| text(corpus_schemas, arg, built.as_deref()))
        .collect();
    let at = |i: usize| args[i].as_str();
    match case.function.as_str() {
        "encode_protobuf" => encode_protobuf(at(0), at(1), at(2), at(3)),
        "decode_protobuf" => decode_protobuf(at(0), at(1), at(2), at(3)),
        "detect_protobuf_format" => detect_protobuf_format(at(0)),
        other => unreachable!("no function {other}"),
    }
}

#[test]
fn matches_main() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/codec_corpus.json"))
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert!(corpus.cases.len() > 1000, "{} cases", corpus.cases.len());
    let schemas = corpus.schemas;
    let mut failures = Vec::new();
    let mut trapped = BTreeSet::new();
    for case in corpus.cases {
        let name = case.name.clone();
        let expected = case.expected.clone();
        let schemas = schemas.clone();
        // Each case is a thread of its own, with a wasm module's stack.
        let answer = std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(move || ours(&schemas, &case))
            .unwrap_or_else(|error| unreachable!("{error}"))
            .join();
        let Ok(answer) = answer else {
            failures.push(format!("{name}: overflowed the stack or panicked"));
            continue;
        };
        if expected.get("trap").is_some() {
            if answer != TRAPPED {
                failures.push(format!(
                    "{name}: trapped main, and this answers {answer:.200}"
                ));
            }
            trapped.insert(name);
        } else if SHADOWED_ON_MAIN.contains(&name.as_str()) {
            if kept(&answer) == expected["answer"] {
                failures.push(format!("{name}: answers as main did before #1025"));
            }
        } else if kept(&answer) != expected["answer"] {
            failures.push(format!(
                "{name}: {answer:.200} (main {:.200})",
                expected["answer"]
            ));
        }
    }
    let listed: BTreeSet<String> = DIFFERENCES.iter().map(|name| (*name).to_owned()).collect();
    if trapped != listed {
        failures.push(format!("trapped main: {trapped:?}, listed: {listed:?}"));
    }
    assert!(
        failures.is_empty(),
        "{} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
