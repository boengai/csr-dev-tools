//! The unified diff format.

use std::ops::Range;

use crate::myers::{Op, diff_ops};
use crate::tokens::split_lines;

/// Create a unified diff string with context lines.
pub fn create_unified_diff(old_text: &str, new_text: &str, context: u32) -> String {
    let ops = diff_ops(&split_lines(old_text), &split_lines(new_text));

    if ops.is_empty() {
        return String::new();
    }

    // Identical texts have a header and no hunks.
    let hunks = hunk_ranges(&ops, context as usize)
        .into_iter()
        .map(|range| hunk(&ops, range));
    std::iter::once("--- text\n+++ text\n".to_string())
        .chain(hunks)
        .collect()
}

/// The ops each hunk covers: every change with its context, merged where two
/// of them touch.
fn hunk_ranges(ops: &[(Op, &str)], context: usize) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for (i, _) in ops
        .iter()
        .enumerate()
        .filter(|(_, (op, _))| *op != Op::Equal)
    {
        let start = i.saturating_sub(context);
        let end = (i + 1 + context).min(ops.len());
        match ranges.last_mut() {
            Some(last) if start <= last.end => last.end = end,
            _ => ranges.push(start..end),
        }
    }
    ranges
}

/// How many lines of one side `ops` hold: every op but the other side's own.
fn lines_without(ops: &[(Op, &str)], other: Op) -> usize {
    ops.iter().filter(|(op, _)| *op != other).count()
}

/// One hunk: its header, then its lines.
fn hunk(ops: &[(Op, &str)], range: Range<usize>) -> String {
    let before = &ops[..range.start];
    let inside = &ops[range];
    // A side starts at the line after those before the hunk, even when the
    // hunk holds none of its lines.
    let mut output = format!(
        "@@ -{},{} +{},{} @@\n",
        lines_without(before, Op::Insert) + 1,
        lines_without(inside, Op::Insert),
        lines_without(before, Op::Delete) + 1,
        lines_without(inside, Op::Delete),
    );

    for &(op, line) in inside {
        let mark = match op {
            Op::Equal => " ",
            Op::Delete => "-",
            Op::Insert => "+",
        };
        let (content, ending) = match line.strip_suffix('\n') {
            Some(content) => (content, "\n"),
            None => (line, "\n\\ No newline at end of file\n"),
        };
        output.extend([mark, content, ending]);
    }

    output
}
