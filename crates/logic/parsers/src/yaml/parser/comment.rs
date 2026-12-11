//! The comment that ends a line: ` #` (a space or tab, then the hash) outside
//! quotes, after a plain, quoted or empty value, a key with no value or a list
//! item. `a#b` and `"# not"` are text. A flow collection with no tag or anchor
//! and a block scalar header are read as they are (`flow::parse_value`,
//! `lines::strip_header_comment`).

use super::scalar::{quoted_end, skip_properties};

/// `content` without the comment that ends it, and the blanks before that.
pub(super) fn strip_trailing(content: &str) -> &str {
    match comment_start(content).and_then(|at| content.get(..at)) {
        Some(kept) => kept.trim_end(),
        None => content,
    }
}

/// Where the comment on `content` starts: the `#`. One pass, from the start of
/// the line to the first comment, so a long line is read once.
fn comment_start(content: &str) -> Option<usize> {
    let mut rest = content.trim_start();
    while let Some(after) = rest.strip_prefix("- ") {
        rest = after.trim_start();
    }
    let value = skip_properties(rest);
    let has_properties = value.len() < rest.len();
    let at = content.len() - value.len();
    if value.starts_with('#') {
        return Some(at);
    }
    if value.starts_with(['"', '\'']) {
        // A quoted key or scalar. Text after the closing quote that is not a
        // comment or a colon is left as it is.
        let after = value.get(quoted_end(value)?..)?;
        let spaced = after.trim_start_matches([' ', '\t']);
        return if spaced.starts_with('#') && spaced.len() < after.len() {
            Some(content.len() - after.len())
        } else {
            let written = spaced.strip_prefix(':')?.strip_prefix([' ', '\t'])?;
            value_comment_start(content, content.len() - written.len())
        };
    }
    if value.starts_with(['[', '{']) {
        return has_properties
            .then(|| flow_comment_start(value))
            .flatten()
            .map(|i| at + i);
    }
    // A plain key or scalar: the comment, or the colon that ends a key, comes
    // first.
    let bytes = value.as_bytes();
    for (i, byte) in bytes.iter().enumerate() {
        match byte {
            b'#' if is_blank_before(bytes, i) => return Some(at + i),
            b':' if matches!(bytes.get(i + 1), Some(b' ' | b'\t')) => {
                return value_comment_start(content, at + i + 2);
            }
            _ => {}
        }
    }
    None
}

/// Where the comment starts in the value that begins at `start`, if it has one.
fn value_comment_start(content: &str, start: usize) -> Option<usize> {
    let written = content.get(start..)?.trim_start_matches([' ', '\t']);
    let value = skip_properties(written);
    let at = content.len() - value.len();
    match value.chars().next()? {
        // Whitespace came before it, as the colon is followed by a space.
        '#' => Some(at),
        '"' | '\'' => {
            let after = value.get(quoted_end(value)?..)?;
            let spaced = after.trim_start_matches([' ', '\t']);
            (spaced.starts_with('#') && spaced.len() < after.len())
                .then(|| content.len() - after.len())
        }
        // `flow::parse_value` reads the comment, unless a tag or an anchor
        // makes the whole value text.
        '[' | '{' if value.len() == written.len() => None,
        '[' | '{' => flow_comment_start(value).map(|i| at + i),
        _ => plain_comment_start(value).map(|i| at + i),
    }
}

/// The `#` of the comment after the flow collection `value` starts with. Only
/// what follows the last bracket of the line counts: the collection ends at or
/// before it, so no text of an entry is ever cut, however it is quoted. The
/// cost is that a comment with a bracket in it is kept.
fn flow_comment_start(value: &str) -> Option<usize> {
    let (_, after) = value.rsplit_once([']', '}'])?;
    let start = value.len() - after.len();
    plain_comment_start(after).map(|at| start + at)
}

/// The `#` of the first ` #` or tab-hash in the plain scalar `value`.
fn plain_comment_start(value: &str) -> Option<usize> {
    let bytes = value.as_bytes();
    (1..bytes.len()).find(|&i| bytes.get(i) == Some(&b'#') && is_blank_before(bytes, i))
}

/// Is the byte before `at` a space or a tab?
fn is_blank_before(bytes: &[u8], at: usize) -> bool {
    at.checked_sub(1)
        .and_then(|before| bytes.get(before))
        .is_some_and(|byte| matches!(byte, b' ' | b'\t'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_a_comment_after_each_kind_of_value() {
        for (line, kept) in [
            ("a: 1 # c", "a: 1"),
            ("a: x\t# c", "a: x"),
            ("a: x y   # c", "a: x y"),
            ("a: \"x # y\" # c", "a: \"x # y\""),
            ("a: 'it''s' # c", "a: 'it''s'"),
            ("a: # c", "a:"),
            ("\"k\": # c", "\"k\":"),
            ("\"k\" : 1 # c", "\"k\" : 1"),
            ("- x # c", "- x"),
            ("- - x # c", "- - x"),
            ("- # c", "-"),
            ("- a: 1 # c", "- a: 1"),
            ("x y # c", "x y"),
            ("\"x\" # c", "\"x\""),
            ("a #b: 1", "a"),
            ("a: !!str x # c", "a: !!str x"),
            ("a: &b # c", "a: &b"),
            ("a: &b !!str \"x # y\" # c", "a: &b !!str \"x # y\""),
            ("- &x [1] # c", "- &x [1]"),
            ("- &x [a#b] # c", "- &x [a#b]"),
        ] {
            assert_eq!(strip_trailing(line), kept, "{line:?}");
        }
    }

    #[test]
    fn keeps_what_is_not_a_comment() {
        for line in [
            "a#b: c#d",
            "a: \"# not\"",
            "a: '# not'",
            "a: \"x\"#y",
            "a: it's",
            "a: [1, \"b # c\"]",
            "a: !!str \"x # y\"",
            "a: &b 'x # y'",
            "- &x [1] # see [2]",
            "a: \"unclosed # c",
            "\"unclosed",
            "",
            "-",
            "a:",
        ] {
            assert_eq!(strip_trailing(line), line.trim_end(), "{line:?}");
        }
    }

    #[test]
    fn a_flow_collection_without_properties_keeps_its_comment_for_flow_to_read() {
        assert_eq!(strip_trailing("a: [1] # c"), "a: [1] # c");
        assert_eq!(strip_trailing("a: {b: 1} # c"), "a: {b: 1} # c");
        assert_eq!(strip_trailing("[1] # c"), "[1] # c");
        assert_eq!(strip_trailing("- {a: 1} # c"), "- {a: 1} # c");
    }

    #[test]
    fn a_hash_with_no_blank_before_it_is_text_after_a_quote_or_a_colon() {
        assert_eq!(strip_trailing("\"x\"#y"), "\"x\"#y");
        assert_eq!(strip_trailing("- 'x'#y"), "- 'x'#y");
        assert_eq!(strip_trailing("\"x\" #y"), "\"x\"");
        assert_eq!(strip_trailing("a:\"# y\""), "a:\"# y\"");
        assert_eq!(strip_trailing("a:# y"), "a:# y");
        assert_eq!(strip_trailing("a:b #c"), "a:b");
        assert_eq!(strip_trailing("a:b: c #d"), "a:b: c");
    }

    #[test]
    fn only_a_blank_before_the_hash_makes_a_comment() {
        assert_eq!(plain_comment_start("a#b"), None);
        assert_eq!(plain_comment_start("#b"), None);
        assert_eq!(plain_comment_start("a #b"), Some(2));
        assert_eq!(plain_comment_start("a\t#b"), Some(2));
        assert_eq!(plain_comment_start("a #b #c"), Some(2));
        assert!(!is_blank_before(b"#", 0));
        assert!(is_blank_before(b" #", 1));
        assert!(!is_blank_before(b"a#", 1));
    }

    #[test]
    fn only_a_hash_after_the_last_bracket_ends_an_anchored_collection() {
        assert_eq!(flow_comment_start("[1] # c"), Some(4));
        assert_eq!(flow_comment_start("{a: [1]} # c"), Some(9));
        assert_eq!(flow_comment_start("[1, \"a # b\"]"), None);
        assert_eq!(flow_comment_start("[1] # see [2]"), None);
        assert_eq!(flow_comment_start("[unclosed # c"), None);
    }
}
