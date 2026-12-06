//! The text of a `|` or `>` block scalar.

use super::lines::{BLANK, Line};

/// The scalar whose header is on the line before `start`: the lines deeper than
/// `parent_indent`, folded if `folded`, with the chomping of `indicator`. Also
/// the line after it.
pub(super) fn collect(
    lines: &[Line<'_>],
    start: usize,
    parent_indent: usize,
    folded: bool,
    indicator: &str,
) -> (String, usize) {
    // The text is cut at the indent of its first line that is not blank. A
    // line no deeper than the key is not the scalar's: the scalar is empty,
    // and that line is the next entry's.
    let rest = lines.get(start..).unwrap_or_default();
    let first = rest.iter().position(|line| line.indent != BLANK);
    let block_indent = match first.and_then(|at| rest.get(at)) {
        Some(line) if line.indent > parent_indent => line.indent,
        _ => {
            return (
                empty(rest, first, indicator),
                start + first.unwrap_or(rest.len()),
            );
        }
    };

    let text: Vec<(&str, bool)> = rest
        .iter()
        .take_while(|line| line.indent >= block_indent)
        .map(|line| {
            (
                line.content.get(block_indent..).unwrap_or_default(),
                line.has_break,
            )
        })
        .collect();
    let end = start + text.len();

    // Trailing blank lines belong to the chomping, not to the text.
    let kept = text
        .iter()
        .rposition(|(text, _)| !text.is_empty())
        .map_or(0, |last| last + 1);
    let trailing_breaks = text.iter().skip(kept).filter(|(_, ends)| *ends).count();
    let final_break = kept
        .checked_sub(1)
        .and_then(|last| text.get(last))
        .is_some_and(|(_, ends)| *ends);
    let text: Vec<&str> = text.iter().take(kept).map(|(text, _)| *text).collect();

    let mut result = if folded { fold(&text) } else { text.join("\n") };
    // `-` strips the final line break, clip (the default) keeps one, and `+`
    // keeps it and the blank lines after it. Text that ends the input with no
    // line break has none to keep.
    if final_break && !indicator.ends_with('-') {
        result.push('\n');
        if indicator.ends_with('+') {
            result.push_str(&"\n".repeat(trailing_breaks));
        }
    }
    (result, end)
}

/// A scalar with no text: `+` keeps the blank lines before the next line, the
/// others drop them.
fn empty(rest: &[Line<'_>], first: Option<usize>, indicator: &str) -> String {
    if !indicator.ends_with('+') {
        return String::new();
    }
    let blank = rest.get(..first.unwrap_or(rest.len())).unwrap_or_default();
    "\n".repeat(blank.iter().filter(|line| line.has_break).count())
}

/// A line break between two lines of text folds to a space, and one followed by
/// blank lines is dropped for them. A line indented more than the text keeps the
/// breaks around it.
fn fold(text: &[&str]) -> String {
    let mut result = String::new();
    let mut previous_more: Option<bool> = None;
    let mut blanks = 0;
    for line in text {
        if line.is_empty() {
            blanks += 1;
            continue;
        }
        let more = line.starts_with([' ', '\t']);
        if let Some(previous_more) = previous_more {
            let folds = !previous_more && !more;
            if blanks == 0 {
                result.push(if folds { ' ' } else { '\n' });
            } else if !folds {
                result.push('\n');
            }
        }
        result.push_str(&"\n".repeat(blanks));
        result.push_str(line);
        previous_more = Some(more);
        blanks = 0;
    }
    result
}
