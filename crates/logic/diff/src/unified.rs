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
    let mut output = "--- text\n+++ text\n".to_string();
    // The next line of each side, and how many ops lie before it.
    let (mut old_line, mut new_line, mut passed) = (1, 1, 0);
    for range in hunk_ranges(&ops, context as usize) {
        // No change lies between two hunks, so each op there is a line of both
        // sides. Counting on from the last hunk reads each op once.
        let gap = range.start - passed;
        old_line += gap;
        new_line += gap;
        passed = range.end;

        let inside = &ops[range];
        let old_count = lines_without(inside, Op::Insert);
        let new_count = lines_without(inside, Op::Delete);
        let header = format!(
            "@@ -{} +{} @@\n",
            format_range(old_line, old_count),
            format_range(new_line, new_count)
        );
        output.push_str(&header);
        output.extend(inside.iter().flat_map(|&(op, line)| marked(op, line)));
        old_line += old_count;
        new_line += new_count;
    }
    output
}

/// One side of a hunk header the way GNU diff and patch write it.
///
/// `start` is the first line of the range, counting from 1. A range of one line
/// leaves its count out (`3`). An empty range names the line before the change
/// (`2,0`, or `0,0` at the top of the file), which is where `patch` looks for
/// it. Anything else is `start,count`.
fn format_range(start: usize, count: usize) -> String {
    match count {
        0 => format!("{},0", start - 1),
        1 => start.to_string(),
        _ => format!("{start},{count}"),
    }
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

/// One line of a hunk, in the parts it is written from.
fn marked(op: Op, line: &str) -> [&str; 3] {
    let mark = match op {
        Op::Equal => " ",
        Op::Delete => "-",
        Op::Insert => "+",
    };
    match line.strip_suffix('\n') {
        Some(content) => [mark, content, "\n"],
        None => [mark, line, "\n\\ No newline at end of file\n"],
    }
}
