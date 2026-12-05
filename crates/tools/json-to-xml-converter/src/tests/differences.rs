//! The two numbers `main` converts wrongly and this Tool does not (#754, found
//! by Devin on #595; the bug on `main` is #755). `main`'s `parsers` wasm reads
//! JSON with `serde_json` without `float_roundtrip`, so it reads
//! `1.0000000000000003` one ULP off and refuses `1.7976931348623158e308`,
//! which rounds to `f64::MAX`; `JSON.parse` reads both, and so does this Tool.
//! The differential corpus holds neither, so none of its answers moves: this
//! list is where the difference is held, each answering as stated.

use super::javascript::corpus;
use super::{json_to_xml_text, xml_to_json_text};

struct Difference {
    input: &'static str,
    /// What `main` answered, from `parsers` built without `float_roundtrip`.
    /// The `Invalid JSON: ` is the codec shell's narration (`corpus.mjs`): the
    /// `json-tools` package it asks for the parse error refuses the number too.
    main: Result<&'static str, &'static str>,
    /// What this Tool answers: what `JSON.parse` and `String(number)` give.
    ours: Result<&'static str, &'static str>,
    reason: &'static str,
}

const DIFFERENCES: [Difference; 2] = [
    Difference {
        input: "{\"a\":1.0000000000000003}",
        main: Ok("<a>1.0000000000000004</a>\n"),
        ours: Ok("<a>1.0000000000000002</a>\n"),
        reason: "main rounds the digits to the next double",
    },
    Difference {
        input: "{\"a\":1.7976931348623158e308}",
        main: Err("Invalid JSON: number out of range at line 1 column 27"),
        ours: Ok("<a>1.7976931348623157e+308</a>\n"),
        reason: "main refuses a number that rounds to the largest double, and narrates it as a JSON error",
    },
];

fn owned(answer: Result<&str, &str>) -> Result<String, String> {
    answer.map(str::to_owned).map_err(str::to_owned)
}

#[test]
fn each_difference_comes_out_as_stated() {
    for difference in &DIFFERENCES {
        assert_eq!(
            json_to_xml_text(difference.input),
            owned(difference.ours),
            "{}",
            difference.reason
        );
        assert_ne!(difference.main, difference.ours, "{}", difference.reason);
    }
}

/// The corpus is `main`'s own answers: a listed difference is not in it, or
/// the differential test would fail on it.
#[test]
fn no_difference_is_in_the_corpus() {
    let cases = corpus();
    for difference in &DIFFERENCES {
        assert!(
            cases
                .iter()
                .all(|case| case.mode != "json-to-xml" || case.input != difference.input),
            "{}",
            difference.input
        );
    }
}

/// XML → JSON reads the same digits with Rust's own parser, which rounds
/// correctly on `main` too: the two agree there, and it is no difference.
#[test]
fn xml_to_json_reads_the_two_numbers_as_main_does() {
    assert_eq!(
        xml_to_json_text("<a>1.0000000000000003</a>").unwrap(),
        "{\n  \"a\": 1.0000000000000002\n}"
    );
    assert_eq!(
        xml_to_json_text("<a>1.7976931348623158e308</a>").unwrap(),
        "{\n  \"a\": 1.7976931348623157e+308\n}"
    );
}
