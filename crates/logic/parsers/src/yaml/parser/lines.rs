//! The lines of a document: its indentation, and what a block scalar makes of
//! the lines under its header.

use super::comment::strip_trailing;
use super::scalar::split_key_value;

pub(super) struct Line<'a> {
    /// Spaces and tabs, in bytes; [`BLANK`] for a blank line in a block scalar.
    pub(super) indent: usize,
    pub(super) content: &'a str,
    /// Does a line break end it? Only the input's last line may lack one, and
    /// a block scalar that ends there has no final line break.
    pub(super) has_break: bool,
}

/// The indent of a blank line inside a block scalar: deeper than any other, so
/// the scalar takes it, and never the indent a scalar's text is cut at.
pub(super) const BLANK: usize = usize::MAX;

/// The lines that hold something. A comment after a value ends it (see
/// `comment.rs`); the lines of a block scalar are its text as written (a `#`
/// line, a blank line and trailing spaces are kept), and are the lines under its
/// header that are deeper than the header's column.
pub(super) fn read(input: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    // Inside a block scalar: the column its text must be deeper than, and the
    // indent of its text once its first line is read.
    let mut block: Option<(usize, Option<usize>)> = None;
    for piece in input.split_inclusive('\n') {
        let has_break = piece.ends_with('\n');
        let line = piece.strip_suffix('\n').unwrap_or(piece);
        let indent = ascii_indent(line);
        if let Some((column, text_indent)) = block {
            // Only spaces and tabs make a line blank; its spaces past the
            // text's indent are text.
            if line.trim_matches([' ', '\t']).is_empty() {
                out.push(Line {
                    indent: BLANK,
                    content: line,
                    has_break,
                });
                continue;
            }
            let inside = match text_indent {
                Some(text_indent) => indent >= text_indent,
                None => indent > column,
            };
            if inside {
                block = Some((column, Some(text_indent.unwrap_or(indent))));
                out.push(Line {
                    indent,
                    content: line,
                    has_break,
                });
                continue;
            }
            block = None;
        }
        let content = line.trim_end();
        if content.trim().is_empty() || content.trim_start().starts_with('#') {
            continue;
        }
        let content = strip_trailing(strip_header_comment(content));
        block = block_scalar_column(content, indent).map(|column| (column, None));
        out.push(Line {
            indent,
            content,
            has_break,
        });
    }
    out
}

/// The leading spaces and tabs of `line`. Other whitespace is text: counting
/// it would cut a block scalar's lines inside a character.
fn ascii_indent(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

/// The column a block scalar's text must be deeper than, if the line at
/// `indent` opens one: `key: |` (the key's column, after any `- `) or `- >-`
/// (the dash's column).
fn block_scalar_column(content: &str, indent: usize) -> Option<usize> {
    let mut rest = content.trim();
    let mut column = indent;
    let mut dash = None;
    while let Some(after) = rest
        .strip_prefix('-')
        .filter(|after| after.starts_with(' '))
    {
        dash = Some(column);
        let next = after.trim_start();
        column += rest.len() - next.len();
        rest = next;
    }
    if is_block_indicator(rest) {
        return dash;
    }
    // The value as the block reader takes it, so `a: "x: |` opens nothing.
    let (_, value) = split_key_value(rest)?;
    is_block_indicator(value.trim()).then_some(column)
}

/// `content` without a comment after its block scalar header: `a: |- # note`
/// reads as `a: |-`. Any other line is returned as it is. The value is found
/// once, as the block reader takes it, so a quoted `a: "x: | #y"` is kept whole.
fn strip_header_comment(content: &str) -> &str {
    let Some(value) = written_value(content) else {
        return content;
    };
    let indicator = if value
        .get(1..)
        .is_some_and(|rest| rest.starts_with(['-', '+']))
    {
        2
    } else {
        1
    };
    let after = value.get(indicator..).unwrap_or_default();
    if after.starts_with([' ', '\t']) && after.trim_start().starts_with('#') {
        content
            .get(..content.len() - after.len())
            .unwrap_or(content)
    } else {
        content
    }
}

/// The value written on a line, after any `- ` and a `key: `, when it starts
/// like a block scalar header. It is the end of `content`.
fn written_value(content: &str) -> Option<&str> {
    let mut rest = content.trim_start();
    while let Some(after) = rest
        .strip_prefix('-')
        .filter(|after| after.starts_with(' '))
    {
        rest = after.trim_start();
    }
    let value = if rest.starts_with(['|', '>']) {
        rest
    } else {
        split_key_value(rest)?.1.trim_start()
    };
    value.starts_with(['|', '>']).then_some(value)
}

pub(super) fn is_block_indicator(value: &str) -> bool {
    matches!(value, "|" | "|-" | "|+" | ">" | ">-" | ">+")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(input: &str) -> Vec<(usize, &str, bool)> {
        read(input)
            .iter()
            .map(|line| (line.indent, line.content, line.has_break))
            .collect()
    }

    #[test]
    fn keeps_only_lines_with_content_and_counts_their_indent_in_bytes() {
        assert_eq!(
            summary("a \n\n  # c\n\u{3000}b #d\n\t- e"),
            [(0, "a", true), (0, "\u{3000}b", true), (1, "\t- e", false)]
        );
    }

    #[test]
    fn a_block_scalar_keeps_the_lines_that_are_its_text() {
        assert_eq!(
            summary("a: |- # note\n  x\n  # y\n\n  z  \n# c\nb: 1"),
            [
                (0, "a: |-", true),
                (2, "  x", true),
                (2, "  # y", true),
                (BLANK, "", true),
                (2, "  z  ", true),
                (0, "b: 1", false),
            ]
        );
    }

    #[test]
    fn a_comment_ends_a_value_but_not_a_block_scalars_text() {
        assert_eq!(
            summary("a: 1 # n\nb: x |  # y\nc: |  # z\n  t # kept\n- d # e"),
            [
                (0, "a: 1", true),
                (0, "b: x |", true),
                (0, "c: |", true),
                (2, "  t # kept", true),
                (0, "- d", false),
            ]
        );
    }

    #[test]
    fn finds_the_column_a_block_scalar_must_be_deeper_than() {
        assert_eq!(block_scalar_column("a: |", 0), Some(0));
        assert_eq!(block_scalar_column("- a: >-", 2), Some(4));
        assert_eq!(block_scalar_column("- |", 2), Some(2));
        assert_eq!(block_scalar_column("- - |+", 0), Some(2));
        assert_eq!(block_scalar_column("a: \"x: |\"", 0), None);
        assert_eq!(block_scalar_column("a: x |", 0), None);
        assert_eq!(block_scalar_column("|", 0), None);
    }

    #[test]
    fn only_a_header_loses_its_comment() {
        assert_eq!(strip_header_comment("a: |+ # c"), "a: |+");
        assert_eq!(strip_header_comment("a: > #c"), "a: >");
        assert_eq!(strip_header_comment("- a: |"), "- a: |");
        assert_eq!(strip_header_comment("a: |x # c"), "a: |x # c");
        // Not a header: `strip_trailing` takes its comment.
        assert_eq!(strip_header_comment("a: x | # y"), "a: x | # y");
        assert_eq!(strip_header_comment("a: \"x: | # y\""), "a: \"x: | # y\"");
    }
}
