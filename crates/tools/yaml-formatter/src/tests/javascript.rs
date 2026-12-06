//! The differential test: the Tool against what `main` answered in Node, over
//! `tests/javascript/corpus.json`, which `corpus.mjs` writes from `main`'s own
//! `parsers` wasm package. The corpus holds the cases of `main`'s spec and
//! journey, block and flow styles, comments, anchors and aliases (a pile of
//! them that would be a billion strings), tags, directives, several documents,
//! block scalars, Unicode and keys that sort differently by byte and by
//! letter, line endings, a byte order mark, sources cut short or broken, lines
//! taken out or moved, and maps nested up to 300 deep. Each is written under the
//! four settings the controls can hold (two spaces and four, sorted and not), and
//! a sixth under an indent the select does not list as well. Eighteen sources of
//! up to 400 KB are kept as a length and a hash. Every one runs on a stack as
//! small as WebAssembly's.

use serde::Deserialize;
use ui::text::trim_js;

use super::*;

/// What `main` answered: whether it formatted, and the text it showed.
#[derive(Deserialize, PartialEq, Debug)]
struct Answer(bool, String);

/// The length (in UTF-16 code units) and the FNV-1a hash (of the UTF-8 bytes) of
/// an answer too long to keep.
#[derive(Deserialize)]
struct Digest {
    ok: bool,
    length: usize,
    hash: String,
}

#[derive(Deserialize)]
struct Case {
    source: String,
    #[serde(default)]
    blank: bool,
    out: Option<[Answer; 4]>,
    long: Option<[Digest; 4]>,
    /// An indent the select does not list, and the answers under it, unsorted and sorted.
    other: Option<(u32, Answer, Answer)>,
}

#[derive(Deserialize)]
struct Huge {
    unit: String,
    times: usize,
    out: [Digest; 4],
}

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
    huge: Vec<Huge>,
}

fn corpus() -> Corpus {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 1700, "the corpus lost its cases");
    assert_eq!(corpus.huge.len(), 18, "the corpus lost its long sources");
    corpus
}

/// Settings in the corpus's order: 2 spaces, 4 spaces, 2 sorted, 4 sorted.
const SETTINGS: [(&str, bool); 4] = [("2", false), ("4", false), ("2", true), ("4", true)];

/// What the Tool shows for `source` under the settings the controls hold.
fn made(source: &str, indent: &str, sort: bool) -> Answer {
    match format(source, &chosen(indent, sort)) {
        Ok(text) => Answer(true, text),
        Err(message) => Answer(false, message),
    }
}

/// Runs `body` on a stack of the size WebAssembly's is, as the page runs it.
fn on_a_page_sized_stack(body: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(body)
        .unwrap_or_else(|error| unreachable!("{error}"))
        .join()
        .unwrap_or_else(|_| unreachable!("the thread panicked"));
}

fn fnv1a(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

fn matches_digest(answer: &Answer, digest: &Digest) -> bool {
    answer.0 == digest.ok
        && answer.1.encode_utf16().count() == digest.length
        && fnv1a(&answer.1) == digest.hash
}

#[test]
fn every_source_formats_as_main_formats_it() {
    on_a_page_sized_stack(|| {
        for case in corpus().cases {
            // The shell shows the empty state for a source that is blank to
            // JavaScript's `trim`, so `main` asks for nothing.
            assert_eq!(
                trim_js(&case.source).is_empty(),
                case.blank,
                "{:?}",
                case.source
            );
            if case.blank {
                continue;
            }
            for (at, (indent, sort)) in SETTINGS.into_iter().enumerate() {
                let got = made(&case.source, indent, sort);
                match (&case.out, &case.long) {
                    (Some(out), _) => {
                        assert_eq!(got, out[at], "{:?} at {indent} sorted {sort}", case.source);
                    }
                    (None, Some(long)) => {
                        assert!(
                            matches_digest(&got, &long[at]),
                            "{:?} at {indent} sorted {sort}",
                            case.source
                        );
                    }
                    (None, None) => unreachable!("{:?} has no answer", case.source),
                }
            }
            if let Some((indent, plain, sorted)) = case.other {
                let indent = indent.to_string();
                assert_eq!(
                    made(&case.source, &indent, false),
                    plain,
                    "{:?} at {indent}",
                    case.source
                );
                assert_eq!(
                    made(&case.source, &indent, true),
                    sorted,
                    "{:?} at {indent} sorted",
                    case.source
                );
            }
        }
    });
}

#[test]
fn every_long_source_formats_as_main_formats_it() {
    on_a_page_sized_stack(|| {
        for huge in corpus().huge {
            let source = huge.unit.repeat(huge.times);
            for (at, (indent, sort)) in SETTINGS.into_iter().enumerate() {
                let got = made(&source, indent, sort);
                let context = format!("{:?} x {} at {indent} sorted {sort}", huge.unit, huge.times);
                assert!(matches_digest(&got, &huge.out[at]), "{context}");
            }
        }
    });
}

/// `main`'s wasm never traps on the corpus, and nor does the Tool: no answer is
/// a panic, which `corpus.mjs` writes as `TRAP …`.
#[test]
fn no_source_makes_main_trap() {
    for case in corpus().cases {
        for answer in case.out.iter().flatten() {
            assert!(!answer.1.starts_with("TRAP"), "{:?}", case.source);
        }
    }
}

/// Whether `main` formatted the case under two spaces, if it kept the answer.
fn first(case: &Case) -> Option<bool> {
    case.out.as_ref().map(|out| out[0].0)
}

#[test]
fn the_corpus_holds_each_kind_of_answer() {
    let cases = corpus().cases;
    let count = |keep: fn(&Case) -> bool| cases.iter().filter(|case| keep(case)).count();
    assert!(count(|case| case.blank) >= 2);
    assert!(count(|case| case.out.as_ref().is_some_and(|out| out[0].1 != out[2].1)) > 300);
    assert!(count(|case| case.out.as_ref().is_some_and(|out| out[0].1 != out[1].1)) > 500);
    assert!(count(|case| first(case) == Some(true)) > 1200);
    assert!(count(|case| first(case) == Some(false)) > 300);
    assert!(count(|case| case.other.is_some()) > 200);
    assert!(count(|case| case.long.is_some()) >= 15);
    assert!(count(|case| case.source.contains('&')) > 40);
    assert!(count(|case| case.source.contains("---")) > 40);
    assert!(count(|case| case.source.contains('#')) > 100);
    assert!(count(|case| case.source.contains('{')) > 100);
    assert!(count(|case| case.source.contains('[')) > 150);
    assert!(count(|case| case.source.contains("\r\n")) > 40);
    assert!(count(|case| case.source.contains(['é', '日', '😀'])) > 40);
}
