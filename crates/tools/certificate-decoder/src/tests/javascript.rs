//! The differential test: the Tool against what `main`'s Certificate Decoder
//! answered in Node, over `tests/javascript/corpus.json`, which `corpus.mjs`
//! writes by running `main`'s own `CertificateDecoder.tsx` (its `compute` and
//! `notices`) over its `certificate-decoder.ts` and its `certificate` wasm
//! package, with the clock fixed at one day. The corpus holds the certificates
//! of `main`'s journeys, the fixtures of `logic-certificate`, certificates
//! that `openssl` made (RSA of four sizes, five curves, Ed25519, Ed448, a
//! chain, SAN lists of up to 1,600 names), certificates built piece by piece
//! (names of every kind, dates that are not dates, serials, keys, signature
//! algorithms, and the extensions the reading knows and does not), each of
//! those cut, changed and nested out of shape, the PEM text in every width,
//! line end, label, damage and company, text for each check before the
//! reading, and sources of up to 200,000 characters, kept as a prefix and a unit.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

/// What `main` made of a source: rows of label, value, whether there is a
/// Copy, and what it takes when that is not the value, and the notices said of
/// them; or the message it failed with; or nothing, for a source the shell
/// never runs.
/// A row's label, value, whether it has a Copy, and what the Copy takes.
type Row = (String, String, u8, Option<String>);

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    blank: bool,
    rows: Option<Vec<Row>>,
    notices: Option<Vec<String>>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct Case {
    source: String,
    #[serde(flatten)]
    answer: Answer,
}

#[derive(Deserialize)]
struct Huge {
    prefix: String,
    unit: String,
    times: usize,
    #[serde(flatten)]
    answer: Answer,
}

#[derive(Deserialize)]
struct Corpus {
    now: i64,
    cases: Vec<Case>,
    huge: Vec<Huge>,
}

fn corpus() -> Corpus {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 2000, "the corpus lost its cases");
    assert_eq!(corpus.huge.len(), 55, "the corpus lost its long sources");
    assert_eq!(corpus.now, 1_772_323_200_000);
    corpus
}

/// Holds the Tool to one answer of `main`'s.
fn agrees(source: &str, answer: &Answer, now: i64) {
    let context = || format!("{:?}", source.chars().take(200).collect::<String>());
    if trim_js(source).is_empty() {
        // The shell shows the empty state and never runs the Tool.
        assert!(answer.blank, "{}", context());
        return;
    }
    match (certificate_rows(source, now), &answer.error) {
        (Err(got), Some(expected)) => assert_eq!(&got, expected, "{}", context()),
        (Err(got), None) => panic!("{}: failed with {got}", context()),
        (Ok(rows), Some(expected)) => {
            panic!("{}: made {} rows, not {expected}", context(), rows.len())
        }
        (Ok(rows), None) => {
            let got: Vec<_> = rows
                .iter()
                .map(|row| {
                    (
                        row.label.clone(),
                        row.value.clone(),
                        u8::from(row.copy),
                        row.copy_value.clone(),
                    )
                })
                .collect();
            assert_eq!(Some(got), answer.rows, "{}", context());
            assert_eq!(Some(rows::notices(&rows)), answer.notices, "{}", context());
        }
    }
}

#[test]
fn every_source_reads_as_main_reads_it() {
    let corpus = corpus();
    for case in &corpus.cases {
        agrees(&case.source, &case.answer, corpus.now);
    }
}

#[test]
fn every_long_source_reads_as_main_reads_it() {
    let corpus = corpus();
    for huge in &corpus.huge {
        let source = format!("{}{}", huge.prefix, huge.unit.repeat(huge.times));
        agrees(&source, &huge.answer, corpus.now);
    }
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let corpus = corpus();
    let answers: Vec<&Answer> = corpus
        .cases
        .iter()
        .map(|case| &case.answer)
        .chain(corpus.huge.iter().map(|huge| &huge.answer))
        .collect();
    let count =
        |keep: &dyn Fn(&Answer) -> bool| answers.iter().filter(|answer| keep(answer)).count();
    let said = |part: &'static str| {
        move |answer: &Answer| answer.error.as_deref().is_some_and(|e| e.starts_with(part))
    };
    assert!(count(&|answer| answer.rows.is_some()) > 800);
    assert!(count(&|answer| answer.blank) >= 6);
    assert!(count(&said("Input too large")) >= 15);
    assert!(count(&said("This appears to be a private key")) >= 30);
    assert!(count(&said("This does not appear to be a certificate")) >= 300);
    assert!(count(&said("Certificate format not recognized")) >= 900);
    let noticed = |prefix: &'static str| {
        answers
            .iter()
            .filter(|answer| {
                answer
                    .notices
                    .as_ref()
                    .is_some_and(|n| n.iter().any(|n| n.starts_with(prefix)))
            })
            .count()
    };
    assert!(noticed("Expired") >= 5);
    assert!(noticed("Not yet valid") >= 5);
    assert!(noticed("Malformed dates") >= 2);
    assert!(count(&|answer| answer.rows.as_ref().is_some_and(|rows| rows.len() >= 12)) >= 1);
}
