//! Diffs as runs of unchanged, removed and added text.

use crate::myers::{Op, diff_ops};
use crate::tokens::{split_lines, split_words};
use crate::types::DiffChange;

/// Compute line-level diff between two texts.
/// Returns a Vec of `DiffChange`, where each entry is a contiguous run of
/// added, removed, or unchanged lines.
pub fn diff_lines(old_text: &str, new_text: &str) -> Vec<DiffChange> {
    runs(diff_ops(&split_lines(old_text), &split_lines(new_text)))
}

/// Compute word-level diff between two strings.
/// Returns a Vec of `DiffChange` at word granularity.
pub fn diff_words(old_text: &str, new_text: &str) -> Vec<DiffChange> {
    runs(diff_ops(&split_words(old_text), &split_words(new_text)))
}

/// Merge consecutive same-type operations into `DiffChange` entries.
fn runs(ops: Vec<(Op, &str)>) -> Vec<DiffChange> {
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
