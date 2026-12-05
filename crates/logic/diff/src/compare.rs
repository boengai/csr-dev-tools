//! Two texts, compared as Text Diff and JSON Diff show them: the rows beside
//! each other, and the unified diff to copy.

use crate::budget::Budget;
use crate::changes::runs;
use crate::myers::diff_ops;
use crate::rows::{Row, side_by_side};
use crate::tokens::{count_lines, split_lines};
use crate::unified::unified;

/// The most text, both sides together, that is compared. `main` has no limit,
/// and two texts of tens of megabytes stop its tab.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

/// The most lines, both sides together, that are compared.
pub const MAX_LINES: usize = 250_000;

/// The most side-by-side rows that are kept. A page of a hundred thousand rows
/// is a page that does not scroll; the unified diff has all of them.
pub const MAX_ROWS: usize = 3_000;

/// How much of the texts there is to compare: more than [`MAX_BYTES`] or
/// [`MAX_LINES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TooLarge {
    Bytes,
    Lines,
}

/// What comparing two texts gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    /// The first [`MAX_ROWS`] of the rows.
    pub rows: Vec<Row>,
    /// How many rows the texts have in all, more than `rows` holds when they
    /// have more than [`MAX_ROWS`].
    pub total_rows: usize,
    /// The unified diff, three lines of context, as `main`'s Copy takes it.
    pub unified: String,
    /// Whether the diff is the shortest. It is not when the texts differ in
    /// so many places that finding it would take more work than a diff may
    /// ([`Budget`]): the lines the texts start and end with in common are then
    /// unchanged, and all of what lies between them is removed, then added.
    pub minimal: bool,
}

/// `original` against `modified`: `main`'s `computeSideBySideDiff` and
/// `createUnifiedDiff` of one run of the diff. Two empty texts have no rows and
/// no diff.
pub fn compare(original: &str, modified: &str) -> Result<Comparison, TooLarge> {
    if original.len() + modified.len() > MAX_BYTES {
        return Err(TooLarge::Bytes);
    }
    // Counted first: 8 MiB of newlines are 8 million lines, and taking them
    // is what the limit is there to spare.
    if count_lines(original) + count_lines(modified) > MAX_LINES {
        return Err(TooLarge::Lines);
    }
    let (old, new) = (split_lines(original), split_lines(modified));
    let script = diff_ops(&old, &new, &mut Budget::new());
    let unified = unified(&script.ops, 3);
    let changes = runs(script.ops);
    let (rows, total_rows) = side_by_side(&changes, MAX_ROWS, &mut Budget::new());
    Ok(Comparison {
        rows,
        total_rows,
        unified,
        minimal: script.minimal,
    })
}
