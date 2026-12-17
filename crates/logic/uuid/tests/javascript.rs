//! The differential test: `count` against the clamp in `main`'s
//! `src/wasm/uuid.ts` as Node runs it, and `uuid_v4` against RFC 9562 §5.4
//! written with bit operations, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus. A count is written as text in it,
//! as `String` writes it, since JSON has neither NaN nor Infinity.

use logic_uuid::{count, uuid_v4};
use serde::Deserialize;

#[derive(Deserialize)]
struct Count {
    input: String,
    count: usize,
}

#[derive(Deserialize)]
struct Uuid {
    bytes: [u8; 16],
    uuid: String,
}

#[derive(Deserialize)]
struct Corpus {
    counts: Vec<Count>,
    uuids: Vec<Uuid>,
}

/// `Number(text)` for the texts the corpus holds.
fn number(text: &str) -> Option<f64> {
    match text {
        "NaN" => Some(f64::NAN),
        "Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        _ => text.parse().ok(),
    }
}

#[test]
fn every_count_is_held_as_main_holds_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.counts.len() > 600, "the corpus lost its counts");
    for answer in corpus.counts {
        let input = &answer.input;
        assert_eq!(count(number(input).unwrap()), answer.count, "{input:?}");
    }
}

#[test]
fn every_draw_is_a_uuid_as_the_reference_writes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.uuids.len() > 500, "the corpus lost its draws");
    for answer in corpus.uuids {
        assert_eq!(uuid_v4(answer.bytes), answer.uuid, "{:?}", answer.bytes);
    }
}
