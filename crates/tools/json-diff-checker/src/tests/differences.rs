//! The two numbers `main` reads wrongly and this Tool does not (the bug on
//! `main` is #755; the same two are held in the JSON to XML converter). `main`'s
//! `json-tools` wasm reads JSON with `serde_json` without `float_roundtrip`, so
//! it reads `1.0000000000000003` one ULP off and refuses
//! `1.7976931348623158e308`, which rounds to `f64::MAX`; `JSON.parse` reads
//! both, and so does this Tool. The differential corpus holds neither, so none
//! of its answers moves: this list is where the difference is held, each
//! answering as stated. The bounds the Tool adds (`bounds.rs`) are the other
//! difference: `main` has none.

use super::diff;
use super::javascript::corpus;

struct Difference {
    input: &'static str,
    /// What `main` answered, from `json-tools` built without `float_roundtrip`:
    /// the text it compared, or the error it showed.
    main: Result<&'static str, &'static str>,
    /// The text this Tool compares, as its row texts say, joined by newlines.
    ours: &'static str,
    reason: &'static str,
}

const DIFFERENCES: [Difference; 2] = [
    Difference {
        input: "{\"a\":1.0000000000000003}",
        main: Ok("{\n  \"a\": 1.0000000000000004\n}"),
        ours: "{\n  \"a\": 1.0000000000000002\n}",
        reason: "main rounds the digits to the next double",
    },
    Difference {
        input: "{\"a\":1.7976931348623158e308}",
        main: Err("Original JSON is invalid: number out of range at line 1 column 27"),
        ours: "{\n  \"a\": 1.7976931348623157e+308\n}",
        reason: "main refuses a number that rounds to the largest double",
    },
];

/// The lines of the Original side, as the Tool shows them against a blank one.
fn shown(input: &str) -> String {
    let rows = diff(input, "").unwrap().rows;
    rows.iter()
        .map(|row| row.left.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn each_difference_comes_out_as_stated() {
    for difference in &DIFFERENCES {
        assert_eq!(
            shown(difference.input),
            difference.ours,
            "{}",
            difference.reason
        );
        assert_ne!(
            difference.main,
            Ok(difference.ours),
            "{}",
            difference.reason
        );
    }
}

/// The corpus is `main`'s own answers: a listed difference is not in it, or the
/// differential test would fail on it.
#[test]
fn no_difference_is_in_the_corpus() {
    let cases = corpus();
    for difference in &DIFFERENCES {
        assert!(
            cases
                .iter()
                .all(|case| case.original != difference.input && case.modified != difference.input),
            "{}",
            difference.input
        );
    }
}
