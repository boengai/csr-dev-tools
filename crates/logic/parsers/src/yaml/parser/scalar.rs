//! A scalar: a quoted string, `null`, a boolean, a number or a bare string. A
//! block map's key is split off its line and decoded here too.

use serde_json::Value;

use crate::json;

pub(super) fn parse(text: &str) -> Value {
    if quoted_end(text) == Some(text.len()) {
        return Value::String(unquote(text));
    }
    match text {
        "null" | "~" | "Null" | "NULL" => Value::Null,
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        _ => json::number(text).unwrap_or_else(|| Value::String(text.to_string())),
    }
}

/// The end (just past the closing quote) of the quoted scalar `text` starts
/// with. In double quotes a backslash escapes the next character; in single
/// quotes `''` is a quote.
pub(super) fn quoted_end(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let quote = *bytes.first()?;
    if !matches!(quote, b'"' | b'\'') {
        return None;
    }
    let mut at = 1;
    for _ in 0..bytes.len() {
        let Some(&byte) = bytes.get(at) else {
            break;
        };
        if byte == b'\\' && quote == b'"' {
            at += 2;
        } else if byte != quote {
            at += 1;
        } else if quote == b'\'' && bytes.get(at + 1) == Some(&b'\'') {
            at += 2;
        } else {
            return Some(at + 1);
        }
    }
    None
}

/// The text of the quoted scalar `text` (quotes included). A single-quoted one
/// keeps its backslashes; a double-quoted one is decoded in one pass, so one
/// escape cannot make another.
pub(super) fn unquote(text: &str) -> String {
    let inner = text
        .get(1..text.len().saturating_sub(1))
        .unwrap_or_default();
    if text.starts_with('\'') {
        return inner.replace("''", "'");
    }
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            push_escaped(&mut out, chars.next());
        } else {
            out.push(c);
        }
    }
    out
}

/// What the character `next` after a backslash stands for; one this reader
/// does not decode is kept with its backslash.
fn push_escaped(out: &mut String, next: Option<char>) {
    match next {
        Some('n') => out.push('\n'),
        Some('t') => out.push('\t'),
        Some('r') => out.push('\r'),
        Some('0') => out.push('\0'),
        Some(escaped @ ('\\' | '"' | '/' | ' ')) => out.push(escaped),
        Some(other) => {
            out.push('\\');
            out.push(other);
        }
        None => out.push('\\'),
    }
}

/// A block map key as text: a quoted one is decoded, a plain one is as written.
pub(super) fn key_text(key: &str) -> String {
    if quoted_end(key) == Some(key.len()) {
        unquote(key)
    } else {
        key.to_string()
    }
}

/// A line's key and the text after its colon. A quoted key is returned with its
/// quotes, for [`key_text`], and a quoted scalar that holds a colon is no key.
pub(super) fn split_key_value(content: &str) -> Option<(&str, &str)> {
    if content.starts_with(['"', '\'']) {
        let (key, rest) = content.split_at_checked(quoted_end(content)?)?;
        return match rest.strip_prefix(": ") {
            Some(value) => Some((key, value)),
            None => (rest == ":").then_some((key, "")),
        };
    }
    if let Some(pair) = content.split_once(": ") {
        return Some(pair);
    }
    let key = content.strip_suffix(':').filter(|key| !key.is_empty())?;
    Some((key, ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_pairs() {
        assert_eq!(split_key_value("a: b: c"), Some(("a", "b: c")));
        assert_eq!(split_key_value("a:b:"), Some(("a:b", "")));
        assert_eq!(split_key_value(":"), None);
        assert_eq!(split_key_value("a:b"), None);
        assert_eq!(split_key_value("\"a: b\": c"), Some(("\"a: b\"", "c")));
        assert_eq!(split_key_value("'é':"), Some(("'é'", "")));
        assert_eq!(split_key_value("\"a\" : c"), None);
        assert_eq!(split_key_value("\"a\":c"), None);
        assert_eq!(split_key_value("\"a: c"), None);
        assert_eq!(split_key_value("\""), None);
        assert_eq!(split_key_value(r#""a\"b": 1"#), Some((r#""a\"b""#, "1")));
    }

    #[test]
    fn finds_the_end_of_a_quoted_scalar() {
        assert_eq!(quoted_end(r#""a\"b" x"#), Some(6));
        assert_eq!(quoted_end("'it''s' x"), Some(7));
        assert_eq!(quoted_end("'abc''d'"), Some(8));
        assert_eq!(quoted_end(r#""a\""#), None);
        assert_eq!(quoted_end("'a"), None);
        assert_eq!(quoted_end("a"), None);
        assert_eq!(quoted_end(""), None);
        assert_eq!(quoted_end("\"é\\é\" x"), Some(7));
    }

    #[test]
    fn decodes_quotes_each_their_own_way() {
        assert_eq!(unquote(r#""a\nb\\n""#), "a\nb\\n");
        assert_eq!(unquote(r#""\t\r\0\/\ \"""#), "\t\r\0/ \"");
        assert_eq!(unquote(r#""\x41\q""#), "\\x41\\q");
        assert_eq!(unquote(r#""a\""#), "a\\");
        assert_eq!(unquote(r"'a\n''b'"), "a\\n'b");
        assert_eq!(unquote(r#""""#), "");
        assert_eq!(key_text(r#""a\nb""#), "a\nb");
        assert_eq!(key_text(r"'a\nb'"), "a\\nb");
        assert_eq!(key_text("plain"), "plain");
        assert_eq!(key_text(r#""a"b"#), r#""a"b"#);
    }

    #[test]
    fn reads_the_kinds_of_scalar() {
        assert_eq!(parse("~"), Value::Null);
        assert_eq!(parse("TRUE"), Value::Bool(true));
        assert_eq!(parse("False"), Value::Bool(false));
        assert_eq!(parse("-3"), Value::from(-3));
        assert_eq!(parse("'3'"), Value::from("3"));
        assert_eq!(parse("\"a\" b"), Value::from("\"a\" b"));
        assert_eq!(parse("\""), Value::from("\""));
        assert_eq!(parse("yes"), Value::from("yes"));
    }
}
