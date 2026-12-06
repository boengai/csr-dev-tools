//! What the codecs need of JavaScript's strings, which `main`'s parsers are
//! written on: its whitespace, its quotes and a cut at UTF-16 units.

/// A character that `String.prototype.trim` and the regular expression `\s`
/// take as white space: the Unicode space separators, the line terminators, and
/// U+FEFF. It is not `char::is_whitespace`, which counts U+0085 and not U+FEFF.
pub(crate) const fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `trim()`.
pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// `trimEnd()`.
pub(crate) fn trim_end(text: &str) -> &str {
    text.trim_end_matches(is_js_space)
}

/// `/^\s+/` removed: the text after its leading white space.
pub(crate) fn skip_spaces(text: &str) -> &str {
    text.trim_start_matches(is_js_space)
}

/// The text after at least one white space character, as `\s+` reads it.
pub(crate) fn skip_spaces1(text: &str) -> Option<&str> {
    let rest = skip_spaces(text);
    (rest.len() < text.len()).then_some(rest)
}

/// `\w`: an ASCII letter or digit, or `_`.
pub(crate) const fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The text after `word`, which is ASCII, where it starts `text` in any case:
/// what a pattern's `/i` flag reads for a word of letters.
pub(crate) fn strip_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let head = text.as_bytes().get(..word.len())?;
    if !head.eq_ignore_ascii_case(word.as_bytes()) {
        return None;
    }
    text.get(word.len()..)
}

/// `unquoteName`: the name trimmed, and without the pair of quotes (`"`, `` ` ``
/// or `'`) that wraps it. A lone quote leaves nothing, as `slice(1, -1)` does.
pub(crate) fn unquote_name(name: &str) -> String {
    let trimmed = trim(name);
    let wrapped = ['"', '`', '\'']
        .into_iter()
        .any(|quote| trimmed.starts_with(quote) && trimmed.ends_with(quote));
    if !wrapped {
        return trimmed.to_owned();
    }
    let inner = trimmed.get(1..trimmed.len().saturating_sub(1));
    inner.unwrap_or_default().to_owned()
}

/// `text.slice(0, units)`: the first `units` UTF-16 units. A cut in the middle
/// of a pair leaves half of it, which a Rust string holds as U+FFFD (ADR-0032
/// decision 4).
pub(crate) fn prefix_units(text: &str, units: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let width = c.len_utf16();
        if used + width > units {
            if used < units {
                out.push('\u{fffd}');
            }
            break;
        }
        out.push(c);
        used += width;
    }
    out
}

/// `(\w+)` at the start of the text: the word, which is not empty, and what
/// follows it.
pub(crate) fn word(text: &str) -> Option<(&str, &str)> {
    let end = text.find(|c| !is_word(c)).unwrap_or(text.len());
    let (word, rest) = text.split_at_checked(end)?;
    (!word.is_empty()).then_some((word, rest))
}
