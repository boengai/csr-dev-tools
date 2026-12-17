//! The differential test: the Tool's diff against what `main`'s Text Diff
//! answered in Node (`tests/javascript/corpus.json`). `corpus.mjs` writes the
//! corpus by running `main`'s own `computeSideBySideDiff`, `createUnifiedDiff`
//! and `computeLineDiff` over `main`'s own wasm diff, on hand-picked pairs and
//! seeded random ones. The Tool answers each as `main` does: the same rows,
//! numbered and marked alike, the same words marked in a changed pair, the same
//! unified diff, and the same changed runs of lines. The pairs are all under
//! the bounds the Tool adds, so there is no difference to name.

use logic_diff::diff_lines;
use serde::Deserialize;
use ui::shells::comparator::{Change, DiffCell, Mark};

use super::*;

#[derive(Deserialize)]
struct Case {
    label: String,
    original: String,
    modified: String,
    /// `[1 added, 2 removed, 0 neither, value]` of each run of lines.
    lines: Vec<(u8, String)>,
    /// `[left number, left type, left text, left spans, right …]` of each row.
    rows: Vec<Row>,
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
fn every_pair_is_shown_as_main_shows_it() {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    assert!(corpus.cases.len() > 2_000, "the corpus lost its pairs");
    for case in corpus.cases {
        let shown = diff(&case.original, &case.modified).unwrap();
        let label = &case.label;
        assert_eq!(
            shown.unified, case.unified,
            "{label}: {:?} {:?}",
            case.original, case.modified
        );
        assert_eq!(
            shown.rows.len(),
            case.rows.len(),
            "{label}: {:?} {:?}",
            case.original,
            case.modified
        );
        for (row, expected) in shown.rows.iter().zip(&case.rows) {
            let (left, right) = (written(&row.left), written(&row.right));
            let Row(ln, lt, lc, ls, rn, rt, rc, rs) = expected;
            assert_eq!(
                (left.0, left.1, left.2, left.3.as_ref()),
                (*ln, lt.as_str(), lc.as_str(), ls.as_ref()),
                "{label}: {:?} {:?}",
                case.original,
                case.modified
            );
            assert_eq!(
                (right.0, right.1, right.2, right.3.as_ref()),
                (*rn, rt.as_str(), rc.as_str(), rs.as_ref()),
                "{label}: {:?} {:?}",
                case.original,
                case.modified
            );
        }
        let runs: Vec<(u8, String)> = diff_lines(&case.original, &case.modified)
            .into_iter()
            .map(|run| (u8::from(run.added) + 2 * u8::from(run.removed), run.value))
            .collect();
        assert_eq!(
            runs, case.lines,
            "{label}: {:?} {:?}",
            case.original, case.modified
        );
    }
}

/// The corpus covers what the contract names: each kind of row, a changed pair
/// with marked words, a lone removed and a lone added line, and diffs of one
/// hunk and of several.
#[test]
fn the_corpus_holds_every_kind_of_row_and_hunk() {
    let corpus: Corpus =
        serde_json::from_str(include_str!("../../tests/javascript/corpus.json")).unwrap();
    let has = |wanted: &dyn Fn(&Row) -> bool| {
        corpus.cases.iter().any(|case| case.rows.iter().any(wanted))
    };
    assert!(has(&|row| row.1 == "unchanged"));
    assert!(has(&|row| row.1 == "removed"
        && row.5 == "added"
        && row.3.is_some()));
    assert!(has(&|row| row.1 == "removed" && row.5 == "empty"));
    assert!(has(&|row| row.1 == "empty" && row.5 == "added"));
    assert!(
        corpus
            .cases
            .iter()
            .any(|case| case.unified.matches("\n@@").count() >= 2)
    );
    assert!(corpus.cases.iter().any(|case| case.original.contains('\r')));
    assert!(
        corpus
            .cases
            .iter()
            .any(|case| case.original.is_empty() && !case.modified.is_empty())
    );
}
