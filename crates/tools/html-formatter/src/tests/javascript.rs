//! The differential test: the Tool against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `formatter` wasm package. The corpus holds every case of `main`'s spec and
//! its journeys under each of the Tool's four settings (Beautify with 2 spaces,
//! 4 spaces and a tab, and Minify), void and self-closing elements, `<pre>`,
//! `<textarea>`, `<code>`, `<script>` and `<style>` whitespace, inline and block
//! elements, comments, conditional comments, CDATA, doctypes, attributes with
//! quotes and newlines, entities, unclosed and malformed tags, the characters
//! the minifier uses as placeholders, whole pages, documents and token soup drawn
//! at random, markup nested up to 63 levels, and twelve sources of up to 400 KB
//! that it keeps as a length and a hash.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    source: String,
    beautify2: String,
    beautify4: String,
    beautify_tab: String,
    minify: String,
}

/// What `main` answered for a source too long to keep: its length in UTF-16
/// code units, and the FNV-1a hash of its UTF-8 bytes.
#[derive(Deserialize)]
struct Digest {
    length: usize,
    hash: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Huge {
    unit: String,
    times: usize,
    beautify2: Digest,
    beautify4: Digest,
    beautify_tab: Digest,
    minify: Digest,
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
    huge: Vec<Huge>,
}

fn corpus() -> Corpus {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 1500, "the corpus lost its cases");
    assert_eq!(corpus.huge.len(), 12, "the corpus lost its long sources");
    corpus
}

/// What each setting of the Tool makes of `source`: `main`'s four answers, in
/// the order the corpus keeps them.
fn answers(source: &str) -> [String; 4] {
    [
        format(source, &picks("beautify", "2")),
        format(source, &picks("beautify", "4")),
        format(source, &picks("beautify", "tab")),
        format(source, &picks("minify", "2")),
    ]
}

#[test]
fn every_source_formats_as_main_formats_it() {
    for case in corpus().cases {
        // The shell shows the empty state for a source that is blank to
        // JavaScript's `trim`, as `main`'s wrapper answers `''`.
        if trim_js(&case.source).is_empty() {
            for answer in [
                &case.beautify2,
                &case.beautify4,
                &case.beautify_tab,
                &case.minify,
            ] {
                assert_eq!(answer, "", "{:?}", case.source);
            }
            continue;
        }
        let expected = [
            case.beautify2,
            case.beautify4,
            case.beautify_tab,
            case.minify,
        ];
        for (setting, (made, main)) in answers(&case.source).iter().zip(&expected).enumerate() {
            assert_eq!(made, main, "{:?} under setting {setting}", case.source);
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
        let answers = answers(&source);
        let digests = [
            &huge.beautify2,
            &huge.beautify4,
            &huge.beautify_tab,
            &huge.minify,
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
    assert!(count(|case| trim_js(&case.source).is_empty()) >= 2);
    assert!(count(|case| case.beautify2 != case.beautify4) > 500);
    assert!(count(|case| case.beautify2 != case.beautify_tab) > 500);
    assert!(count(|case| case.minify != case.beautify2 && !case.minify.is_empty()) > 1000);
    assert!(count(|case| case.source.contains("<pre")) > 100);
    assert!(count(|case| case.source.contains("<!--")) > 100);
    assert!(count(|case| case.source.contains("<br")) > 50);
    assert!(count(|case| case.source.contains("=\"")) > 100);
}
