//! The differential test: the Tool's answer against what `main`'s JSON Diff
//! answered in Node (`tests/javascript/corpus.json`). `corpus.mjs` writes the
//! corpus by running `JsonDiffChecker.tsx`'s `compute` over `main`'s own
//! `json-tools` and `diff` wasm, on hand-picked texts and seeded random ones.
//! The Tool answers each as `main` does: the same input error, in the same
//! words, for the same side, or the same rows (numbered and marked alike, with
//! the same words marked) and the same unified diff. Two blank texts are the
//! shell's, not the Tool's, and the corpus says which pairs they are. The
//! differences the Tool has are listed in `differences.rs`, and none is in the
//! corpus.

use serde::Deserialize;
use ui::shells::comparator::{Change, DiffCell, Mark};
use ui::text::trim_js;

use super::*;

#[derive(Deserialize)]
pub(super) struct Case {
    pub(super) label: String,
    pub(super) original: String,
    pub(super) modified: String,
    /// Both texts are blank: the shell shows its empty state and computes nothing.
    #[serde(default)]
    blank: bool,
    /// The message `main` showed in the status slot.
    error: Option<String>,
    /// `[left number, left type, left text, left spans, right …]` of each row.
    #[serde(default)]
    rows: Vec<Row>,
    #[serde(default)]
    unified: String,
}

type Spans = Option<Vec<(String, String)>>;

#[derive(Deserialize)]
struct Row(
    Option<usize>,
    String,
    String,
    Spans,
    Option<usize>,
    String,
    String,
    Spans,
);

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

pub(super) fn corpus() -> Vec<Case> {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    corpus.cases
}

/// A cell as the corpus writes it: number, type, text and spans.
fn written(cell: &DiffCell) -> (Option<usize>, &'static str, &str, Spans) {
    let mark = match cell.mark {
        Mark::Unchanged => "unchanged",
        Mark::Added => "added",
        Mark::Removed => "removed",
        Mark::Empty => "empty",
    };
    let spans = cell.spans.as_ref().map(|spans| {
        spans
            .iter()
            .map(|span| {
                let change = match span.change {
                    Change::Equal => "equal",
                    Change::Added => "added",
                    Change::Removed => "removed",
                };
                (change.to_owned(), span.text.clone())
            })
            .collect()
    });
    (cell.number, mark, &cell.text, spans)
}

#[test]
fn every_pair_is_answered_as_main_answers_it() {
    let cases = corpus();
    assert!(cases.len() > 3_000, "the corpus lost its pairs");
    for case in cases {
        let label = format!("{}: {:?} {:?}", case.label, case.original, case.modified);
        if case.blank {
            assert!(trim_js(&case.original).is_empty() && trim_js(&case.modified).is_empty());
            continue;
        }
        let answer = diff(&case.original, &case.modified);
        if let Some(error) = &case.error {
            assert_eq!(answer.as_ref().err(), Some(error), "{label}");
            continue;
        }
        let shown = answer.unwrap_or_else(|error| panic!("{label}: {error}"));
        assert_eq!(shown.unified, case.unified, "{label}");
        assert_eq!(shown.rows.len(), case.rows.len(), "{label}");
        for (row, expected) in shown.rows.iter().zip(&case.rows) {
            let Row(ln, lt, lc, ls, rn, rt, rc, rs) = expected;
            let (left, right) = (written(&row.left), written(&row.right));
            assert_eq!(
                (left.0, left.1, left.2, left.3.as_ref()),
                (*ln, lt.as_str(), lc.as_str(), ls.as_ref()),
                "{label}"
            );
            assert_eq!(
                (right.0, right.1, right.2, right.3.as_ref()),
                (*rn, rt.as_str(), rc.as_str(), rs.as_ref()),
                "{label}"
            );
        }
    }
}

/// The corpus covers what the contract names: each kind of row, an input error
/// for each side, blank sides, nesting at the reader's limit, and the
/// whitespace JavaScript and Rust disagree about.
#[test]
fn the_corpus_holds_every_kind_of_answer() {
    let cases = corpus();
    let has = |wanted: &dyn Fn(&Case) -> bool| cases.iter().any(wanted);
    let says = |case: &Case, text: &str| case.error.as_deref().is_some_and(|e| e.starts_with(text));
    assert!(has(&|c| c.rows.iter().any(|r| r.1 == "unchanged")));
    assert!(has(&|c| c
        .rows
        .iter()
        .any(|r| r.1 == "removed" && r.5 == "added" && r.3.is_some())));
    assert!(has(&|c| c
        .rows
        .iter()
        .any(|r| r.1 == "removed" && r.5 == "empty")));
    assert!(has(&|c| c
        .rows
        .iter()
        .any(|r| r.1 == "empty" && r.5 == "added")));
    assert!(has(&|c| says(c, "Original JSON is invalid: ")));
    assert!(has(&|c| says(c, "Modified JSON is invalid: ")));
    assert!(has(&|c| says(
        c,
        "Original JSON is invalid: recursion limit exceeded"
    )));
    // An error with no side: the text passed the check and failed the normalize.
    assert!(has(&|c| says(c, "expected value at line 1 column 1")));
    assert!(has(&|c| c.blank
        && c.original.is_empty()
        && c.modified.is_empty()));
    assert!(has(&|c| c.original.trim().is_empty()
        && !c.modified.trim().is_empty()
        && c.error.is_none()));
    assert!(has(
        &|c| c.original.contains('\u{feff}') || c.modified.contains('\u{feff}')
    ));
    assert!(has(
        &|c| c.original.contains('\u{85}') || c.modified.contains('\u{85}')
    ));
}
