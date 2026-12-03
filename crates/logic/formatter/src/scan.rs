//! What the scanners share. A scanner holds the characters it has not read as
//! a slice, and takes at least one off it on every turn, so it always ends.

/// The text of one level of indentation.
pub(crate) fn indent_unit(width: u32, use_tabs: bool) -> String {
    if use_tabs {
        "\t".to_string()
    } else {
        " ".repeat(width as usize)
    }
}

/// The most levels a line is indented by. Nesting deeper is still read, and its
/// lines go no further in: the output would otherwise grow with the square of
/// the depth.
pub(crate) const MAX_INDENT_DEPTH: usize = 64;

pub(crate) fn push_indent(out: &mut String, unit: &str, depth: usize) {
    out.extend(std::iter::repeat_n(unit, depth.min(MAX_INDENT_DEPTH)));
}

/// How many of `items` at the start match.
pub(crate) fn run_len<T: Copy>(items: &[T], matches: impl Fn(T) -> bool) -> usize {
    items
        .iter()
        .position(|&item| !matches(item))
        .unwrap_or(items.len())
}

pub(crate) fn skip_whitespace(chars: &[char]) -> &[char] {
    &chars[run_len(chars, char::is_whitespace)..]
}

/// How many of `body` belong to the literal that `quote` opened, the closing
/// quote included. A backslash takes the next character with it. A literal
/// that never closes takes everything.
pub(crate) fn literal_len(body: &[char], quote: char) -> usize {
    let mut chars = body.iter().enumerate();
    while let Some((at, &c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == quote {
            return at + 1;
        }
    }
    body.len()
}

/// Appends the first `len` of `chars` to `out`, and returns the rest.
pub(crate) fn copy<'a>(out: &mut String, chars: &'a [char], len: usize) -> &'a [char] {
    let (taken, rest) = chars.split_at(len);
    out.extend(taken);
    rest
}

/// How many of `body`, which follows a `/*`, run through the closing `*/`.
pub(crate) fn comment_len(body: &[char]) -> Option<usize> {
    body.windows(2)
        .position(|pair| pair == ['*', '/'])
        .map(|at| at + 2)
}
