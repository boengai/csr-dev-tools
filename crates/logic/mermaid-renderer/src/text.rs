//! Text as the JavaScript regular expressions of `main`'s `mermaid-auto-fix.ts`
//! read it: what `\s`, `\w`, `\b`, `^` under the `m` flag and the `i` flag
//! match. Written out, so the app does not carry a regex engine.

/// `\s`, and what `String.prototype.trim` removes. It holds U+FEFF, which
/// Rust's `char::is_whitespace` leaves out, and not U+0085, which it holds.
pub(crate) fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\u{000B}' | '\u{000C}' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    ) || is_line_break(c)
}

/// Where `.` stops, and after which `^` and before which `$` match under `m`.
pub(crate) fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `\w`.
pub(crate) fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// What follows `word` where `text` starts with it, in either letter case, and
/// no letter, digit or `_` comes right after: `^word\b` with the `i` flag.
pub(crate) fn after_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let rest = after_prefix(text, word)?;
    (!rest.starts_with(is_word)).then_some(rest)
}

/// What follows `prefix` where `text` starts with it in either letter case.
pub(crate) fn after_prefix<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    if head.eq_ignore_ascii_case(prefix) {
        text.get(prefix.len()..)
    } else {
        None
    }
}

/// Whether a line, or the space before one, ends at the end of `before`: what
/// `^\s*` finds ahead of a word. Asked at the word rather than from every line
/// start, so a run of blank lines is read once.
pub(crate) fn opens_line(before: &str) -> bool {
    let text = before.trim_end_matches(is_space);
    text.is_empty()
        || before
            .get(text.len()..)
            .is_some_and(|space| space.contains(is_line_break))
}

/// `/^\s*sequenceDiagram/m`.
pub(crate) fn declares_sequence(code: &str) -> bool {
    code.match_indices("sequenceDiagram")
        .any(|(at, _)| code.get(..at).is_some_and(opens_line))
}
