//! Diffs as runs of unchanged, removed and added text.

use crate::budget::Budget;
use crate::myers::{Op, diff_ops};
use crate::tokens::{split_lines, split_words};
use crate::types::DiffChange;

/// Compute line-level diff between two texts.
/// Returns a Vec of `DiffChange`, where each entry is a contiguous run of
/// added, removed, or unchanged lines.
///
/// The diff is the shortest unless it would take more work than a diff may
/// ([`Budget`]): then the lines the two texts start and end with in common are
/// unchanged, and between them all of the old are removed and all of the new
/// added.
pub fn diff_lines(old_text: &str, new_text: &str) -> Vec<DiffChange> {
    let script = diff_ops(
        &split_lines(old_text),
        &split_lines(new_text),
        &mut Budget::new(),
    );
    runs(script.ops)
}

/// Compute word-level diff between two strings.
/// Returns a Vec of `DiffChange` at word granularity, as bounded as
/// [`diff_lines`].
pub fn diff_words(old_text: &str, new_text: &str) -> Vec<DiffChange> {
    words(old_text, new_text, &mut Budget::new())
}

/// [`diff_words`] with the work it may do, which a caller of many shares.
pub(crate) fn words(old_text: &str, new_text: &str, budget: &mut Budget) -> Vec<DiffChange> {
    let script = diff_ops(&split_words(old_text), &split_words(new_text), budget);
    runs(script.ops)
}

/// Merge consecutive same-type operations into `DiffChange` entries.
pub(crate) fn runs(ops: Vec<(Op, &str)>) -> Vec<DiffChange> {
    let mut changes: Vec<DiffChange> = Vec::new();
    for (op, token) in ops {
        let (added, removed) = (op == Op::Insert, op == Op::Delete);
        match changes.last_mut() {
            Some(last) if last.added == added && last.removed == removed => {
                last.value.push_str(token);
            }
            _ => changes.push(DiffChange {
                added,
                removed,
                value: token.to_string(),
            }),
        }
    }
    changes
}
