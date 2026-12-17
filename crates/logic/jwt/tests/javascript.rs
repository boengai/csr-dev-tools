//! The differential test: the decoding against what `main`'s JWT Decoder
//! answered in Node, over `javascript/corpus.json`. `javascript/corpus.mjs`
//! writes the corpus, running `main`'s own `decodeJwt`,
//! `formatPayloadWithTimestamps`, `getExpirationStatus` and `isValidJwt` on
//! about 3,000 tokens: valid ones with random JSON and times round `now`, each
//! class of malformed one, bytes that are not text, and deep and wide ones.

use std::collections::HashMap;

use logic_jwt::{Decoded, decode};
use serde::Deserialize;

#[derive(Deserialize)]
struct Answer {
    error: Option<String>,
    expiry: Option<String>,
    header: Option<String>,
    payload: Option<String>,
    #[serde(rename = "payloadJson")]
    payload_json: Option<String>,
    signature: Option<String>,
}

#[derive(Deserialize)]
struct Case {
    token: String,
    now: i64,
    dates: HashMap<String, String>,
    result: Answer,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

/// What `main`'s Tool shows for a token: the error, or the Expiry row's value
/// and the rows under it.
fn shown(
    decoded: Result<Decoded, logic_jwt::Error>,
) -> (Option<String>, Option<String>, Vec<String>) {
    match decoded {
        Err(error) => (Some(error.to_string()), None, Vec::new()),
        Ok(decoded) => (
            None,
            decoded.expiry.map(|expiry| expiry.text),
            vec![
                decoded.header,
                decoded.payload,
                decoded.payload_json,
                decoded.signature,
            ],
        ),
    }
}

#[test]
fn every_token_reads_as_main_reads_it() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.cases.len() > 2_500, "the corpus lost its inputs");
    let mut decoded = 0;
    for case in corpus.cases {
        // The Tool trims the source before it asks, so the corpus's tokens
        // that carry white space are asked as `main` asks them: trimmed.
        let token = case.token.trim();
        let locale = |ms: i64| case.dates.get(&ms.to_string()).cloned();
        let (error, expiry, rows) = shown(decode(token, Some(case.now), &locale));
        let wanted = case.result;
        assert_eq!(error, wanted.error, "{:?}", case.token);
        assert_eq!(expiry, wanted.expiry, "{:?} at {}", case.token, case.now);
        if wanted.error.is_none() {
            decoded += 1;
            let wanted_rows = vec![
                wanted.header.unwrap_or_default(),
                wanted.payload.unwrap_or_default(),
                wanted.payload_json.unwrap_or_default(),
                wanted.signature.unwrap_or_default(),
            ];
            assert_eq!(rows, wanted_rows, "{:?}", case.token);
        }
    }
    assert!(
        decoded > 1_000,
        "the corpus decodes too few tokens: {decoded}"
    );
}
