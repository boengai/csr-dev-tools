//! Whitespace: in the text that is read, and in the Markdown that is written.

use super::Context;

pub(super) fn ensure_newline(out: &mut String) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
}

pub(super) fn ensure_blank_line(out: &mut String) {
    ensure_newline(out);
    if !out.is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
}

/// Each run of ASCII whitespace becomes one space.
pub(super) fn collapse_whitespace(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut in_run = false;
    for c in text.chars() {
        let space = c.is_ascii_whitespace();
        if !space {
            result.push(c);
        } else if !in_run {
            result.push(' ');
        }
        in_run = space;
    }
    result
}

/// Writes text with its whitespace collapsed. Where a block starts, `[a]: b`
/// is a link definition, which shows nothing, so its bracket is escaped. The
/// label, or the colon, may be in a later element.
pub(super) fn push_text(text: &str, out: &mut String, context: Context) {
    let collapsed = collapse_whitespace(text);
    let text = collapsed.trim_start_matches(' ');
    let opens_label = text.starts_with('[')
        && text
            .split_once(']')
            .is_none_or(|(_, rest)| rest.is_empty() || rest.starts_with(':'));
    if opens_label && starts_block(out, context) {
        // What was trimmed is spaces, one byte each.
        out.push_str(&" ".repeat(collapsed.len() - text.len()));
        out.push('\\');
        out.push_str(text);
    } else {
        out.push_str(&collapsed);
    }
}

/// Does what is written next start a block? After a single line break it may:
/// a heading or a divider ends there. In a link's label it does not, and the
/// brackets of the label have to stay in pairs.
fn starts_block(out: &str, context: Context) -> bool {
    let before = out.trim_end_matches(' ');
    before.is_empty() || before.ends_with("\n\n") || (before.ends_with('\n') && !context.in_link)
}

/// Trims every line's end, keeps at most one blank line in a row, and ends
/// non-empty output with one line end.
pub(super) fn clean_output(markdown: &str) -> String {
    let mut result = String::new();
    let mut after_blank = false;
    for line in markdown.lines().map(str::trim_end) {
        if !(line.is_empty() && after_blank) {
            result.push_str(line);
            result.push('\n');
        }
        after_blank = line.is_empty();
    }
    let trimmed = result.trim();
    if trimmed.is_empty() {
        String::new()
    } else {
        format!("{trimmed}\n")
    }
}
