//! The differential test: the rows against what `main`'s SSH Key Fingerprint drew in Node,
//! over the corpus `logic-ssh-fingerprint` holds (`corpus.mjs` there writes it by running
//! `main`'s own `SshKeyFingerprint.tsx`). The logic crate holds the readings to the same
//! answers, and this holds the labels, the values and the Copy of each row.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

/// A row's label, value, whether it has a Copy, and what the Copy takes.
type Row = (String, String, u8, Option<String>);

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    blank: bool,
    rows: Option<Vec<Row>>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Case {
    source: String,
    #[serde(flatten)]
    answer: Answer,
}

#[derive(Deserialize)]
struct Long {
    prefix: String,
    unit: String,
    times: usize,
    #[serde(flatten)]
    answer: Answer,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
    huge: Vec<Long>,
}

fn corpus() -> Corpus {
    let corpus: Corpus = serde_json::from_str(include_str!(
        "../../../../logic/ssh-fingerprint/tests/javascript/corpus.json"
    ))
    .unwrap();
    assert!(corpus.cases.len() > 5000, "the corpus lost its cases");
    assert_eq!(corpus.huge.len(), 12, "the corpus lost its long sources");
    corpus
}

/// Holds the Tool to one answer of `main`'s.
fn matches_main(source: &str, answer: &Answer) {
    let context = || format!("{:?}", source.chars().take(200).collect::<String>());
    if trim_js(source).is_empty() {
        // The shell shows the empty state and never runs the Tool.
        assert!(answer.blank, "{}", context());
        return;
    }
    match (key_rows(source), &answer.error) {
        (Err(got), Some(expected)) => assert_eq!(&got, expected, "{}", context()),
        (Err(got), None) => panic!("{}: failed with {got}", context()),
        (Ok(rows), Some(expected)) => {
            panic!("{}: made {} rows, not {expected}", context(), rows.len());
        }
        (Ok(rows), None) => {
            let got: Vec<Row> = rows
                .into_iter()
                .map(|row| (row.label, row.value, u8::from(row.copy), row.copy_value))
                .collect();
            assert_eq!(Some(got), answer.rows, "{}", context());
        }
    }
}

#[test]
fn every_source_draws_as_main_draws_it() {
    for case in &corpus().cases {
        matches_main(&case.source, &case.answer);
    }
}

#[test]
fn every_long_source_draws_as_main_draws_it() {
    for long in &corpus().huge {
        let source = format!("{}{}", long.prefix, long.unit.repeat(long.times));
        matches_main(&source, &long.answer);
    }
}
