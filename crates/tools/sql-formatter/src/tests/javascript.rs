//! The differential test: the Tool against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `formatter` wasm package. The corpus holds every case of `main`'s spec and
//! its journeys, every clause the formatter breaks a line at (written both
//! ways round, split by spaces, line breaks and comments, and inside
//! parentheses), everyday queries of each kind, queries drawn from pieces so
//! that the clauses meet in every order, parentheses balanced and not, up to
//! 500 deep, words, literals, operators and comments, characters that are
//! blank to Rust's `trim` and not to JavaScript's and the other way round, and
//! token soup drawn at random, each under the two indents the Indent select
//! lists and the five dialects the Dialect select lists. A seventh of the
//! sources are asked for an indent the select does not list as well, which a
//! saved value can hold. Twelve sources of up to 400 KB are kept as a length
//! and a hash.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
struct Other {
    indent: u8,
    out: String,
}

#[derive(Deserialize)]
struct Case {
    source: String,
    two: String,
    four: String,
    /// Whether `main` answered the same under each of the other dialects.
    agree: bool,
    other: Option<Other>,
}

/// What `main` answered for a source too long to keep: its length in UTF-16
/// code units, and the FNV-1a hash of its UTF-8 bytes.
#[derive(Deserialize)]
struct Digest {
    length: usize,
    hash: String,
}

#[derive(Deserialize)]
struct Huge {
    unit: String,
    times: usize,
    two: Digest,
    four: Digest,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
    huge: Vec<Huge>,
}

fn corpus() -> Corpus {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 2500, "the corpus lost its cases");
    assert_eq!(corpus.huge.len(), 12, "the corpus lost its long sources");
    corpus
}

const DIALECTS: [&str; 5] = ["sql", "postgresql", "mysql", "sqlite", "bigquery"];

/// What the Tool makes of `source` under the select values `dialect` and `indent`.
fn made(source: &str, dialect: &str, indent: &str) -> String {
    format(source, &Picks::encode(&[dialect, indent]))
}

#[test]
fn every_source_formats_as_main_formats_it() {
    for case in corpus().cases {
        // The shell shows the empty state for a source that is blank to
        // JavaScript's `trim`, as `main`'s wrapper answers `''`.
        if trim_js(&case.source).is_empty() {
            assert_eq!((case.two.as_str(), case.four.as_str()), ("", ""));
            continue;
        }
        assert_eq!(
            made(&case.source, "sql", "2"),
            case.two,
            "{:?}",
            case.source
        );
        assert_eq!(
            made(&case.source, "sql", "4"),
            case.four,
            "{:?}",
            case.source
        );
        if let Some(Other { indent, out }) = case.other {
            let got = made(&case.source, "sql", &indent.to_string());
            assert_eq!(&got, &out, "{:?} at {indent}", case.source);
        }
    }
}

/// `main` reads no dialect, and nor does the Tool: whichever the select holds,
/// the answer is the standard dialect's.
#[test]
fn every_dialect_formats_as_main_formats_it() {
    for case in corpus().cases {
        assert!(case.agree, "main read a dialect on {:?}", case.source);
        for dialect in DIALECTS {
            assert_eq!(
                made(&case.source, dialect, "2"),
                made(&case.source, "sql", "2"),
                "{dialect} on {:?}",
                case.source
            );
        }
    }
}

fn fnv1a(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

#[test]
fn every_long_source_formats_as_main_formats_it() {
    for huge in corpus().huge {
        let source = huge.unit.repeat(huge.times);
        for (indent, digest) in [("2", &huge.two), ("4", &huge.four)] {
            let out = made(&source, "sql", indent);
            let context = format!("{:?} x {} at {indent}", huge.unit, huge.times);
            assert_eq!(out.encode_utf16().count(), digest.length, "{context}");
            assert_eq!(fnv1a(&out), digest.hash, "{context}");
        }
    }
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let cases = corpus().cases;
    let count = |keep: fn(&Case) -> bool| cases.iter().filter(|case| keep(case)).count();
    assert!(count(|case| trim_js(&case.source).is_empty()) >= 2);
    assert!(count(|case| case.two != case.four) > 1500);
    assert!(count(|case| case.other.is_some()) > 300);
    assert!(count(|case| case.two.contains("\nFROM")) > 500);
    assert!(count(|case| case.source.contains("--")) > 100);
    assert!(count(|case| case.source.contains("/*")) > 100);
    assert!(count(|case| case.source.contains("((")) > 50);
    assert!(count(|case| case.source.contains('\'')) > 300);
}
