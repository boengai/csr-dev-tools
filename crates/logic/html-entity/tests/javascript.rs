//! The differential test for the conversions: each function against what
//! `main`'s `src/utils/html-entity.ts` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where JavaScript's `String.fromCharCode`, `Number`, `parseInt`,
//! `replaceAll` and regular expressions differ from Rust's strings: code
//! points above U+FFFF, surrogates, numbers past what a double holds, and the
//! order the passes run in.

use logic_html_entity::{EncodeMode, decode, encode};
use serde::Deserialize;

#[derive(Deserialize)]
struct Encode {
    text: String,
    mode: String,
    /// `None` where `encodeHtmlEntities` threw.
    encoded: Option<String>,
}

#[derive(Deserialize)]
struct Decode {
    input: String,
    /// `None` where `decodeHtmlEntities` threw.
    decoded: Option<String>,
}

#[derive(Deserialize)]
struct Corpus {
    encodes: Vec<Encode>,
    decodes: Vec<Decode>,
}

#[test]
fn every_text_is_encoded_as_javascript_encodes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.encodes.len() > 1000, "the corpus lost its texts");
    assert!(corpus.encodes.iter().any(|answer| answer.encoded.is_none()));
    for answer in corpus.encodes {
        let mode = match answer.mode.as_str() {
            "named" => EncodeMode::Named,
            "numeric" => EncodeMode::Numeric,
            other => panic!("a mode the Tool does not have: {other}"),
        };
        assert_eq!(
            encode(&answer.text, mode).ok(),
            answer.encoded,
            "{mode:?} encoding of {:?}",
            answer.text
        );
    }
}

#[test]
fn every_input_is_decoded_as_javascript_decodes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.decodes.len() > 3000, "the corpus lost its inputs");
    assert!(corpus.decodes.iter().any(|answer| answer.decoded.is_none()));
    // The replacement character is what a surrogate left alone becomes.
    assert!(corpus.decodes.iter().any(|answer| {
        answer
            .decoded
            .as_deref()
            .is_some_and(|text| text.contains('\u{fffd}'))
    }));
    for answer in corpus.decodes {
        assert_eq!(
            decode(&answer.input).ok(),
            answer.decoded,
            "decoding of {:?}",
            answer.input
        );
    }
}
