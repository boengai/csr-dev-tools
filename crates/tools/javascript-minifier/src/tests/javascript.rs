//! The differential test: the Tool against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `formatter` wasm package. The corpus holds every case of `main`'s spec and
//! its journeys under each of the Tool's four settings (Minify, and Beautify
//! with 2 spaces, 4 spaces and a tab), with the note `main` shows for each:
//! comments, strings and template literals with braces and holes, line
//! terminators, whitespace of every kind, blocks and statements, scripts drawn
//! at random, token soup, braces nested up to 63 levels, and ten sources of up
//! to 240 KB that it keeps as a length and a hash.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

/// What `main` answered for one setting: the result, and the note beside it.
#[derive(Deserialize)]
pub(super) struct Case {
    pub(super) source: String,
    pub(super) minify: String,
    #[serde(rename = "minifyNote")]
    pub(super) minify_note: String,
    beautify2: String,
    #[serde(rename = "beautify2Note")]
    beautify2_note: String,
    beautify4: String,
    #[serde(rename = "beautify4Note")]
    beautify4_note: String,
    #[serde(rename = "beautifyTab")]
    beautify_tab: String,
    #[serde(rename = "beautifyTabNote")]
    beautify_tab_note: String,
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
    minify: Digest,
    beautify2: Digest,
    beautify4: Digest,
    #[serde(rename = "beautifyTab")]
    beautify_tab: Digest,
}

#[derive(Deserialize)]
pub(super) struct Corpus {
    pub(super) cases: Vec<Case>,
    huge: Vec<Huge>,
}

pub(super) fn corpus() -> Corpus {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 1500, "the corpus lost its cases");
    assert_eq!(corpus.huge.len(), 10, "the corpus lost its long sources");
    corpus
}

/// What each setting of the Tool makes of `source`, in the order the corpus
/// keeps them: Minify, then Beautify with 2 spaces, 4 spaces and a tab.
pub(super) fn answers(source: &str) -> [String; 4] {
    [
        format(source, &chosen("minify", "2")),
        format(source, &chosen("beautify", "2")),
        format(source, &chosen("beautify", "4")),
        format(source, &chosen("beautify", "tab")),
    ]
}

/// The source of the corpus whose regular-expression literal holds a tab and is
/// followed at once by a comment (`/<TAB>-/*`). `main` reads the literal's
/// closing `/` and the comment's first character as one comment, so it
/// drops what follows and the tab is a space. `logic(formatter)` #785 reads
/// the literal and then the comment, as JavaScript does, so under Minify the
/// Tool is to answer otherwise on purpose. Until that merges it is not held
/// to `main`'s Minify answer; the PR after it lists it as a difference, with the
/// answer stated, and removes this list.
const PENDING: [&str; 1] = ["${/b&@<areturn=> \t-/*"];

#[test]
fn every_source_is_processed_as_main_processes_it() {
    for case in corpus().cases {
        let blank = trim_js(&case.source).is_empty();
        let differs =
            super::differences::is_listed(&case.source) || PENDING.contains(&case.source.as_str());
        let expected = [
            (case.minify, case.minify_note),
            (case.beautify2, case.beautify2_note),
            (case.beautify4, case.beautify4_note),
            (case.beautify_tab, case.beautify_tab_note),
        ];
        for (setting, (made, (result, note))) in
            answers(&case.source).iter().zip(expected).enumerate()
        {
            // The shell shows the empty state for a source that is blank to
            // JavaScript's `trim`, as `main`'s wrapper answers `''`; it makes no
            // note for an empty result.
            if blank {
                assert_eq!(result, "", "{:?}", case.source);
                assert_eq!(note, "", "{:?}", case.source);
                continue;
            }
            // Minify is setting 0.
            if differs && setting == 0 {
                continue;
            }
            assert_eq!(*made, result, "{:?} under setting {setting}", case.source);
            if !result.is_empty() {
                assert_eq!(
                    savings::note(&case.source, made),
                    note,
                    "{:?} under setting {setting}",
                    case.source
                );
            }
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
fn every_long_source_is_processed_as_main_processes_it() {
    for huge in corpus().huge {
        let source = huge.unit.repeat(huge.times);
        let answers = answers(&source);
        let digests = [
            &huge.minify,
            &huge.beautify2,
            &huge.beautify4,
            &huge.beautify_tab,
        ];
        for (setting, (made, digest)) in answers.iter().zip(digests).enumerate() {
            let context = format!("{:?} x {} under setting {setting}", huge.unit, huge.times);
            assert_eq!(made.encode_utf16().count(), digest.length, "{context}");
            assert_eq!(fnv1a(made), digest.hash, "{context}");
        }
    }
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let cases = corpus().cases;
    let count = |keep: fn(&Case) -> bool| cases.iter().filter(|case| keep(case)).count();
    assert!(count(|case| trim_js(&case.source).is_empty()) >= 5);
    assert!(count(|case| case.beautify2 != case.beautify4) > 300);
    assert!(count(|case| case.beautify2 != case.beautify_tab) > 300);
    assert!(count(|case| case.minify != case.beautify2 && !case.minify.is_empty()) > 800);
    assert!(count(|case| case.source.contains('`')) > 100);
    assert!(count(|case| case.source.contains("//")) > 100);
    assert!(count(|case| case.source.contains("/*")) > 100);
    // Notes of a result that grew, and of one that shrank.
    assert!(count(|case| case.beautify2_note.contains("(-")) > 50);
    assert!(
        count(|case| case.minify_note.contains("(-"))
            < count(|case| case.minify_note.contains("% sav"))
    );
}
