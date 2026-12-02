//! Where a string ends, and what its escapes stand for.

/// The string that ends at `end` in `inner`, and what follows its closing
/// delimiter, which is `delimiter` bytes long.
pub(super) fn split_string(
    inner: &str,
    end: usize,
    delimiter: usize,
) -> Result<(&str, &str), String> {
    let string = inner.get(..end);
    let after = inner.get(end + delimiter..);
    string
        .zip(after)
        .ok_or_else(|| "Unterminated string".into())
}

/// Where a basic string ends: the index of the first `"` that a backslash does
/// not escape, in `inner` (the text after the opening quote), and whether there
/// was one.
pub(super) fn find_basic_string_end(inner: &str) -> (usize, bool) {
    let mut chars = inner.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '"' => return (at, true),
            _ => {}
        }
    }
    (inner.len(), false)
}

/// Where a triple-quoted string ends in `inner` (the text after the opening
/// delimiter): the index of the closing delimiter. One or two quotes right
/// before the delimiter belong to the string, so the run of quotes is taken
/// whole and the last three are the delimiter.
pub(super) fn find_triple_end(inner: &str, basic: bool) -> Option<usize> {
    let quote = if basic { b'"' } else { b'\'' };
    let bytes = inner.as_bytes();
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if basic && byte == b'\\' {
            at += 2;
        } else if byte == quote {
            let run = bytes.get(at..)?.iter().take_while(|&&b| b == quote).count();
            if run >= 3 {
                // At most two extra quotes may be content.
                return Some(at + (run - 3).min(2));
            }
            at += run;
        } else {
            at += 1;
        }
    }
    None
}

/// Only whitespace or a comment may follow a string's closing quote; anything
/// else would be dropped without a word.
pub(super) fn check_after_string(rest: &str) -> Result<(), String> {
    let rest = rest.trim();
    if rest.is_empty() || rest.starts_with('#') {
        Ok(())
    } else {
        Err(format!("Unexpected text after string: {rest:?}"))
    }
}

/// Decodes the escapes of a basic string. Unknown ones are kept as written,
/// backslash and character, so a Windows path in a basic string is not
/// refused.
pub(in crate::toml_parser::parser) fn unescape_basic_string(raw: &str) -> Result<String, String> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('b') => out.push('\u{8}'),
            Some('f') => out.push('\u{c}'),
            // A quote or a backslash stands for itself.
            Some(escaped @ ('"' | '\\')) => out.push(escaped),
            Some(marker @ ('u' | 'U')) => {
                // Exactly 4 (`\u`) or 8 (`\U`) hex digits, no sign, naming a
                // Unicode scalar value.
                let width = if marker == 'u' { 4 } else { 8 };
                let hex: String = chars.clone().take(width).collect();
                let decoded = (hex.len() == width && hex.bytes().all(|b| b.is_ascii_hexdigit()))
                    .then(|| u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32))
                    .flatten();
                let Some(decoded) = decoded else {
                    return Err(format!("Invalid \\{marker} escape in string"));
                };
                chars.by_ref().take(width).for_each(drop);
                out.push(decoded);
            }
            Some(other) => out.extend(['\\', other]),
            None => out.push('\\'),
        }
    }
    Ok(out)
}

/// The index just past the string that opens at `open` (a `"` or `'`), or the
/// end of `text` when it never closes. A tripled quote opens a triple-quoted
/// string, which ends at its own closing delimiter, not at the next quote.
pub(super) fn skip_string(text: &str, open: usize) -> usize {
    let bytes = text.as_bytes();
    let Some(&quote) = bytes.get(open) else {
        return text.len();
    };
    let basic = quote == b'"';
    let after = open + 1;
    if bytes
        .get(after..)
        .is_some_and(|rest| rest.starts_with(&[quote, quote]))
    {
        let body = after + 2;
        return text
            .get(body..)
            .and_then(|inner| find_triple_end(inner, basic))
            .map_or(text.len(), |end| body + end + 3);
    }
    let Some(inner) = text.get(after..) else {
        return text.len();
    };
    if basic {
        match find_basic_string_end(inner) {
            (end, true) => after + end + 1,
            (_, false) => text.len(),
        }
    } else {
        inner.find('\'').map_or(text.len(), |end| after + end + 1)
    }
}
