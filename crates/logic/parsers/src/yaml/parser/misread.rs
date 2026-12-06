//! The reason for a line that no value of the document takes. The reader is a
//! subset reader: where it would otherwise keep what it read and drop the rest,
//! it refuses with one of these.

use super::document::snippet;
use super::lines::Line;

/// The error for the line at `pos`, which is indented more than the block it
/// follows: that block has no place for it, and the reader would drop it.
pub(super) fn over_indented(lines: &[Line<'_>], pos: usize) -> String {
    let line = lines
        .get(pos)
        .map_or_else(String::new, |line| snippet(line.content));
    // `a: &x` and `- !!map` carry on in an indented block that the reader would
    // otherwise miss: say what it is.
    match pos
        .checked_sub(1)
        .and_then(|before| lines.get(before))
        .and_then(|before| properties_only(before.content))
    {
        Some(Property::Anchor) => {
            format!("an anchor on a block collection is not supported: {line}")
        }
        Some(Property::Tag) => format!("a tag on a block collection is not supported: {line}"),
        None => format!("unexpected indentation: {line}"),
    }
}

enum Property {
    Anchor,
    Tag,
}

/// What a line ends with when its value is an anchor and/or a tag with nothing
/// after them: `&x`, `a: &x`, `- !!map`, `k: &x !!map`.
fn properties_only(line: &str) -> Option<Property> {
    let mut rest = line.trim();
    let mut found = None;
    loop {
        let (head, token) = match rest.rsplit_once([' ', '\t']) {
            Some((head, token)) => (head.trim_end(), token),
            None => ("", rest),
        };
        let property = match token.chars().next() {
            Some('&') => Property::Anchor,
            Some('!') => Property::Tag,
            _ => break,
        };
        // An anchor wins over a tag in the message.
        if !matches!(found, Some(Property::Anchor)) {
            found = Some(property);
        }
        rest = head;
        if rest.is_empty() {
            break;
        }
    }
    (rest.is_empty() || rest.ends_with(':') || rest == "-")
        .then_some(found)
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(before: &str) -> String {
        let lines = [
            Line {
                indent: 0,
                content: before,
                has_break: true,
            },
            Line {
                indent: 2,
                content: "  b: 1",
                has_break: false,
            },
        ];
        over_indented(&lines, 1)
    }

    #[test]
    fn names_an_anchor_or_a_tag_that_a_block_follows() {
        for before in ["a: &x", "- &x", "&x", "k: !!map", "a: !t &x", "a: &x !!map"] {
            let reason = reason(before);
            assert!(
                reason.contains("on a block collection"),
                "{before}: {reason}"
            );
        }
        assert!(reason("a: !t").starts_with("a tag on"));
        assert!(reason("a: !t &x").starts_with("an anchor on"));
        assert!(reason("a: &x !t").starts_with("an anchor on"));
    }

    #[test]
    fn calls_any_other_deeper_line_unexpected_indentation() {
        for before in ["a: 1", "a: &x 1", "a: x &y", "- a", "!x y: 1"] {
            assert_eq!(
                reason(before),
                "unexpected indentation: \"b: 1\"",
                "{before}"
            );
        }
        let lines = [Line {
            indent: 0,
            content: "a",
            has_break: false,
        }];
        assert_eq!(over_indented(&lines, 0), "unexpected indentation: \"a\"");
    }
}
