//! The differential test: `analyze` against what `main`'s SSH Key Fingerprint answered in Node,
//! over `tests/javascript/corpus.json`, which `corpus.mjs` writes by running `main`'s own
//! `SshKeyFingerprint.tsx` (its `compute`) over its `ssh-fingerprint.ts`. The corpus holds the
//! keys of `main`'s journeys, keys that `ssh-keygen` made (RSA of four sizes, three curves,
//! Ed25519, DSA, each with and without a comment), each of those with whitespace of every
//! kind, options before it and more lines after it, blobs of every type built by hand and cut,
//! stretched and retyped, every base64 damage, private keys and text that only looks like one,
//! each size limit, and 1,000 keys damaged at random.

use serde::Deserialize;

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
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 5000, "the corpus lost its cases");
    assert_eq!(corpus.huge.len(), 12, "the corpus lost its long sources");
    corpus
}

/// What `main` shows of a key, as the five rows say it: its type, its size, its comment
/// (`(none)`, with no Copy, for none), and its two fingerprints.
fn info_of(rows: &[Row]) -> SshKeyInfo {
    let value = |at: usize| rows[at].1.clone();
    let key_type = KEY_TYPES
        .iter()
        .find(|name| **name == rows[0].1)
        .unwrap_or_else(|| panic!("a type main does not read: {}", rows[0].1));
    SshKeyInfo {
        bits: value(1).parse().unwrap(),
        comment: if rows[2].2 == 0 {
            String::new()
        } else {
            value(2)
        },
        key_type,
        md5: value(4),
        sha256: value(3),
    }
}

const KEY_TYPES: [&str; 8] = [
    "ecdsa-sha2-nistp256",
    "ecdsa-sha2-nistp384",
    "ecdsa-sha2-nistp521",
    "sk-ecdsa-sha2-nistp256@openssh.com",
    "sk-ssh-ed25519@openssh.com",
    "ssh-dss",
    "ssh-ed25519",
    "ssh-rsa",
];

/// Holds `analyze` to one answer of `main`'s.
fn agrees(source: &str, answer: &Answer) {
    let context = || format!("{:?}", source.chars().take(200).collect::<String>());
    let got = analyze(source);
    match (&answer.rows, &answer.error) {
        (Some(rows), None) => assert_eq!(got, Ok(info_of(rows)), "{}", context()),
        (None, Some(message)) => {
            assert_eq!(
                got.map_err(|failure| failure.to_string()),
                Err(message.clone()),
                "{}",
                context()
            );
        }
        // The shell never runs a blank source, and `analyze` says it is no key.
        _ => {
            assert!(answer.blank, "{}", context());
            assert_eq!(got, Err(Failure::Unrecognised), "{}", context());
        }
    }
}

#[test]
fn every_source_reads_as_main_reads_it() {
    for case in &corpus().cases {
        agrees(&case.source, &case.answer);
    }
}

#[test]
fn every_long_source_reads_as_main_reads_it() {
    for long in &corpus().huge {
        let source = format!("{}{}", long.prefix, long.unit.repeat(long.times));
        agrees(&source, &long.answer);
    }
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let corpus = corpus();
    let answers: Vec<&Answer> = corpus
        .cases
        .iter()
        .map(|case| &case.answer)
        .chain(corpus.huge.iter().map(|long| &long.answer))
        .collect();
    let count =
        |keep: &dyn Fn(&Answer) -> bool| answers.iter().filter(|answer| keep(answer)).count();
    let said = |part: &'static str| {
        move |answer: &Answer| answer.error.as_deref().is_some_and(|e| e.starts_with(part))
    };
    assert!(count(&|answer| answer.rows.is_some()) > 2500);
    assert!(count(&|answer| answer.blank) >= 4);
    assert!(count(&said("Input too large")) >= 20);
    assert!(count(&said("This appears to be a private key")) >= 40);
    assert!(count(&said("SSH key format not recognized")) >= 2000);
    for key_type in KEY_TYPES {
        let of_type = |answer: &Answer| {
            answer
                .rows
                .as_ref()
                .is_some_and(|rows| rows[0].1 == key_type)
        };
        assert!(count(&of_type) >= 20, "{key_type}");
    }
    for bits in ["1024", "2048", "3072", "4096", "384", "521", "0"] {
        let of_size = |answer: &Answer| answer.rows.as_ref().is_some_and(|rows| rows[1].1 == bits);
        assert!(count(&of_size) >= 5, "{bits} bits");
    }
    assert!(count(&|answer| answer.rows.as_ref().is_some_and(|rows| rows[2].2 == 0)) >= 100);
}
