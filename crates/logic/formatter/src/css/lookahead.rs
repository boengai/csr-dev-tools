//! What the formatter reads ahead for: where a statement ends, and the tokens
//! that hide a colon or a comment opener.
//!
//! Each scan holds what it has not read as a slice and takes at least one
//! character off it on every turn, so it always ends.

use crate::scan::{comment_len, literal_len, skip_whitespace};

/// How many of `body`, which follows the position where a statement starts,
/// belong to it: up to its first `{`, `;` or `}` outside strings, comments and
/// parentheses. All of `body` if it has none.
pub(super) fn statement_len(body: &[char]) -> usize {
    let mut rest = body;
    let mut parens = 0usize;
    while let [c, tail @ ..] = rest {
        let at = body.len() - rest.len();
        rest = match (*c, tail) {
            // An escaped character is never structural.
            ('\\', [_, after @ ..]) => after,
            (quote @ ('"' | '\''), _) => &tail[literal_len(tail, quote)..],
            ('/', ['*', comment @ ..]) => &comment[comment_len(comment).unwrap_or(comment.len())..],
            // An unquoted url's text (`x/*y`) is not a comment.
            ('u' | 'U', _) => after_unquoted_url(body, at).unwrap_or(tail),
            ('(', _) => {
                parens += 1;
                tail
            }
            (')', _) => {
                parens = parens.saturating_sub(1);
                tail
            }
            ('{' | ';' | '}', _) if parens == 0 => return at,
            _ => tail,
        };
    }
    body.len()
}

pub(super) fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// What follows the unquoted `url(...)` that starts at `at`, its `)` included.
/// `None` if `url(` is not there, is the end of a longer name, or its argument
/// is quoted (a string takes that). A `)` after a backslash does not close it,
/// and one that never comes takes everything.
pub(super) fn after_unquoted_url(chars: &[char], at: usize) -> Option<&[char]> {
    let (name, body) = chars.get(at..)?.split_at_checked(4)?;
    let before = at.checked_sub(1).and_then(|before| chars.get(before));
    if !name.iter().map(char::to_ascii_lowercase).eq("url(".chars())
        || before.is_some_and(|&c| is_name_char(c))
    {
        return None;
    }
    let argument = skip_whitespace(body);
    if matches!(argument.first(), Some('"' | '\'')) {
        return None;
    }
    Some(&argument[literal_len(argument, ')')..])
}

/// The parenthesis depth that counts for a feature colon: 0 inside a
/// `selector(...)` test.
pub(super) fn feature_parens(parens: usize, selector_parens: usize) -> usize {
    if selector_parens > 0 && parens >= selector_parens {
        0
    } else {
        parens
    }
}

/// Whether `text` ends in the function name `selector`, as in
/// `@supports selector(...)`.
pub(super) fn ends_with_selector_name(text: &str) -> bool {
    let name = "selector";
    let Some(at) = text.len().checked_sub(name.len()) else {
        return false;
    };
    let (before, found) = (text.get(..at), text.get(at..));
    found.is_some_and(|found| found.eq_ignore_ascii_case(name))
        && !before
            .and_then(|before| before.chars().next_back())
            .is_some_and(is_name_char)
}
