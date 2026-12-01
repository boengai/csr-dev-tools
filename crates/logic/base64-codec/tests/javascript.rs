//! The differential test for the conversions: each function against what
//! `main`'s `src/utils/base64.ts` and `isValidBase64` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus. It
//! covers where `atob`, `btoa`, `TextEncoder`, `TextDecoder` and JavaScript's
//! regular expressions differ from Rust's strings: non-ASCII text, padding,
//! whitespace, text that is not Base64, and bytes that are not UTF-8.

use logic_base64_codec::{decode, encode, is_valid};
use serde::Deserialize;

#[derive(Deserialize)]
struct Encode {
    text: String,
    encoded: String,
}

#[derive(Deserialize)]
struct Decode {
    input: String,
    valid: bool,
    /// `None` where `decodeBase64` threw.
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
    assert!(corpus.encodes.len() > 500, "the corpus lost its texts");
    for answer in corpus.encodes {
        assert_eq!(encode(&answer.text), answer.encoded, "{:?}", answer.text);
    }
}

#[test]
fn every_input_is_valid_as_javascript_judges_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.decodes.len() > 3000, "the corpus lost its inputs");
    assert!(corpus.decodes.iter().any(|answer| answer.valid));
    assert!(corpus.decodes.iter().any(|answer| !answer.valid));
    for answer in corpus.decodes {
        assert_eq!(
            is_valid(&answer.input),
            answer.valid,
            "validity of {:?}",
            answer.input
        );
    }
}

#[test]
fn every_input_is_decoded_as_javascript_decodes_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("javascript/corpus.json")).unwrap();
    assert!(corpus.decodes.iter().any(|answer| answer.decoded.is_none()));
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
