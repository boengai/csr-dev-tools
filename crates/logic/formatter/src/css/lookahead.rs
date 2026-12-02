//! What the formatter reads ahead for: where a statement ends, and the tokens
//! that hide a colon or a comment opener.

/// Where the statement that starts at `from` ends: its first `{`, `;` or `}`
/// outside strings, comments and parentheses. The text's length if it has none.
pub(super) fn statement_end(chars: &[char], from: usize) -> usize {
    let len = chars.len();
    let mut i = from;
    let mut parens = 0usize;
    while i < len {
        let c = chars[i];
        match c {
            '\\' => i += 1,
            '"' | '\'' => {
                i += 1;
                while i < len && chars[i] != c {
                    if chars[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            '/' if chars.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < len && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 1;
            }
            // An unquoted url's text (`x/*y`) is not a comment.
            'u' | 'U' if starts_url(chars, i) => {
                if let Some(end) = unquoted_url_end(chars, i) {
                    i = end;
                    continue;
                }
            }
            '(' => parens += 1,
            ')' => parens = parens.saturating_sub(1),
            '{' | ';' | '}' if parens == 0 => return i,
            _ => {}
        }
        i += 1;
    }
    len
}

/// Whether the name that `chars[i..]` starts is `url(`, and not the end of a
/// longer name.
pub(super) fn starts_url(chars: &[char], i: usize) -> bool {
    chars
        .get(i..i + 4)
        .is_some_and(|name| name.iter().map(char::to_ascii_lowercase).eq("url(".chars()))
        && (i == 0 || !is_name_char(chars[i - 1]))
}

pub(super) fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// Where the unquoted `url(` that opens at `i` ends, past its `)`. `None` when
/// the argument is quoted: a string takes that.
pub(super) fn unquoted_url_end(chars: &[char], i: usize) -> Option<usize> {
    let mut j = i + 4;
    while j < chars.len() && chars[j].is_whitespace() {
        j += 1;
    }
    if matches!(chars.get(j), Some('"' | '\'')) {
        return None;
    }
    while j < chars.len() {
        match chars[j] {
            '\\' => j += 1,
            ')' => return Some(j + 1),
            _ => {}
        }
        j += 1;
    }
    Some(chars.len())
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
