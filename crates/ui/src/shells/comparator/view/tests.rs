//! What a comparison comes to once it is a diff: the notices beside the rows,
//! the budget of marked words, and the words for texts too large to compare.

use super::super::diff::{Change, DiffCell, DiffSpan, Mark};
use super::*;

/// What a comparison of the whole of its rows says nothing about.
const WHOLE: Shape = Shape {
    total_rows: 0,
    minimal: true,
};

const NONE: [&str; 0] = [];

/// A cell of `runs` runs of words, or of none when it is not `marked`.
fn cell(runs: usize, marked: bool) -> DiffCell {
    let span = DiffSpan {
        text: "w".to_owned(),
        change: Change::Equal,
    };
    DiffCell {
        number: Some(1),
        text: "w".to_owned(),
        spans: marked.then(|| vec![span; runs]),
        mark: Mark::Unchanged,
    }
}

/// A Tool's row is here the number of runs it holds on each side, and the shell's
/// row of it has that many, if the words are marked.
fn row(runs: usize, marked: bool) -> DiffRow {
    DiffRow {
        left: cell(runs, marked),
        right: cell(runs, marked),
    }
}

fn assemble(rows: Vec<usize>, shape: Shape) -> Diff {
    Diff::assemble(rows, |runs| 2 * runs, row, "patch".to_owned(), shape)
}

fn marked(diff: &Diff) -> Vec<bool> {
    diff.rows
        .iter()
        .map(|row| row.left.spans.is_some() && row.right.spans.is_some())
        .collect()
}

#[test]
fn thousands_are_grouped_by_three() {
    for (n, text) in [
        (0, "0"),
        (7, "7"),
        (999, "999"),
        (1_000, "1,000"),
        (3_000, "3,000"),
        (250_000, "250,000"),
        (1_234_567, "1,234,567"),
    ] {
        assert_eq!(thousands(n), text);
    }
}

#[test]
fn texts_too_large_say_how_much_there_is() {
    assert_eq!(
        too_large("Unable", Over::Bytes(8 * 1024 * 1024)),
        "Unable — the two texts together are over 8 MiB"
    );
    assert_eq!(
        too_large("Unable", Over::Lines(250_000)),
        "Unable — the two texts together are over 250,000 lines"
    );
}

#[test]
fn a_diff_keeps_its_rows_and_unified_diff_and_says_nothing_of_a_whole_one() {
    let diff = assemble(vec![2, 0], WHOLE);
    assert_eq!(diff.rows, [row(2, true), row(0, true)]);
    assert_eq!(diff.unified, "patch");
    assert_eq!(diff.notices, NONE);
}

#[test]
fn rows_the_texts_have_more_of_are_said_to_be_cut() {
    let shape = Shape {
        total_rows: 3_001,
        ..WHOLE
    };
    let diff = assemble(vec![0; 3_000], shape);
    assert_eq!(
        diff.notices,
        ["Showing the first 3,000 of 3,001 rows. Copy has the whole unified diff."]
    );
    // The rows it holds are all of the rows it has: nothing is cut.
    let shape = Shape {
        total_rows: 3_000,
        ..WHOLE
    };
    assert_eq!(assemble(vec![0; 3_000], shape).notices, NONE);
}

#[test]
fn a_diff_that_may_not_be_the_shortest_says_so_before_the_rows_cut() {
    let shape = Shape {
        total_rows: 5,
        minimal: false,
    };
    let diff = assemble(vec![0; 2], shape);
    assert_eq!(diff.notices.len(), 2);
    assert!(diff.notices[0].starts_with("The texts differ in so many places"));
    assert!(diff.notices[1].starts_with("Showing the first 2 of 5 rows."));
    let alone = assemble(
        vec![0],
        Shape {
            total_rows: 1,
            minimal: false,
        },
    );
    assert_eq!(alone.notices.len(), 1);
}

/// 10,000 runs a side are the whole budget: the one row fits, and a row of one
/// run more does not.
#[test]
fn the_budget_of_runs_is_exact() {
    let fits = assemble(vec![10_000], WHOLE);
    assert_eq!(marked(&fits), [true]);
    assert_eq!(fits.notices, NONE);
    assert_eq!(marked(&assemble(vec![10_000, 1], WHOLE)), [true, false]);
    assert_eq!(marked(&assemble(vec![10_001], WHOLE)), [false]);
}

/// Rows are marked while they fit, and once one does not, no later one is,
/// though a small one would fit what is left. The rows that do not are never
/// made into runs.
#[test]
fn words_are_marked_in_the_rows_before_the_first_that_does_not_fit_and_it_is_said() {
    let diff = assemble(vec![1_000, 6_000, 5_000, 1, 0], WHOLE);
    assert_eq!(marked(&diff), [true, true, false, false, false]);
    assert_eq!(diff.rows[2], row(5_000, false));
    assert_eq!(
        diff.notices,
        ["The words that changed are marked in the first 2 rows only."]
    );
}

#[test]
fn rows_that_mark_no_words_cost_no_runs_and_are_no_cut() {
    let diff = assemble(vec![0; 30], WHOLE);
    assert_eq!(marked(&diff), [true; 30]);
    assert_eq!(diff.notices, NONE);
}
