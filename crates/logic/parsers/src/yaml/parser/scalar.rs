//! A scalar: a quoted string, `null`, a boolean, a number or a bare string. A
//! block map's key is split off its line and decoded here too.

use serde_json::Value;

use super::escape;
use crate::json;

pub(super) fn parse(text: &str) -> Result<Value, String> {
    if quoted_end(text) == Some(text.len()) {
        return unquote(text).map(Value::String);
    }
    Ok(match text {
        "null" | "~" | "Null" | "NULL" => Value::Null,
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        _ => json::number(text).unwrap_or_else(|| Value::String(text.to_string())),
    })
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
/// keeps its backslashes; a double-quoted one is decoded in one pass with the
/// YAML 1.2 escape set (see `escape.rs`), and a bad escape is an error.
pub(super) fn unquote(text: &str) -> Result<String, String> {
    let inner = text
        .get(1..text.len().saturating_sub(1))
        .unwrap_or_default();
    if text.starts_with('\'') {
        return Ok(inner.replace("''", "'"));
    }
    escape::decode(inner)
}

/// A block map key as text: a quoted one is decoded, a plain one is as written.
pub(super) fn key_text(key: &str) -> Result<String, String> {
    if quoted_end(key) == Some(key.len()) {
        unquote(key)
    } else {
        Ok(key.to_string())
    }
}

/// `text` past the tags and anchors it starts with, and the blanks after them:
/// a quoted scalar may follow (`!!str "x # y"`).
pub(super) fn skip_properties(text: &str) -> &str {
    let mut rest = text;
    while rest.starts_with(['!', '&']) {
        let Some(end) = rest.find([' ', '\t']) else {
            return rest;
        };
        rest = rest
            .get(end..)
            .unwrap_or_default()
            .trim_start_matches([' ', '\t']);
    }
    rest
}

/// A line's key and the text after its colon. A quoted key is returned with its
/// quotes (and any tag or anchor before them), for [`key_text`], and a quoted
/// scalar that holds a colon is no key. Blanks may stand between a key and its
/// colon (`a : 1`, `"a" : 1`) and the key is returned without them; `a :b` has
/// no colon that ends a key.
pub(super) fn split_key_value(content: &str) -> Option<(&str, &str)> {
    let scalar = skip_properties(content);
    if scalar.starts_with(['"', '\'']) {
        let end = content.len() - scalar.len() + quoted_end(scalar)?;
        let (key, after) = content.split_at_checked(end)?;
        let value = after.trim_start_matches([' ', '\t']).strip_prefix(':')?;
        return match value.strip_prefix([' ', '\t']) {
            Some(value) => Some((key, value)),
            None => value.is_empty().then_some((key, value)),
        };
    }
    let colon = content
        .as_bytes()
        .windows(2)
        .position(|pair| matches!(pair, b": " | b":\t"));
    let (key, value) = match colon {
        Some(at) => {
            let (key, rest) = content.split_at_checked(at)?;
            (key, rest.get(2..)?)
        }
        None => (content.strip_suffix(':').filter(|key| !key.is_empty())?, ""),
    };
    Some((key.trim_end_matches([' ', '\t']), value))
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
        assert_eq!(split_key_value("\"a\":c"), None);
        assert_eq!(split_key_value("\"a: c"), None);
        assert_eq!(split_key_value("\""), None);
        assert_eq!(split_key_value(r#""a\"b": 1"#), Some((r#""a\"b""#, "1")));
    }

    #[test]
    fn blanks_before_the_colon_are_not_the_key() {
        assert_eq!(split_key_value("a : c"), Some(("a", "c")));
        assert_eq!(split_key_value("a \t:"), Some(("a", "")));
        assert_eq!(split_key_value("a\t: c"), Some(("a", "c")));
        assert_eq!(split_key_value("a:\tc"), Some(("a", "c")));
        assert_eq!(split_key_value("a :b"), None);
        assert_eq!(split_key_value("\"a\" : c"), Some(("\"a\"", "c")));
        assert_eq!(split_key_value("'a'\t:\tc"), Some(("'a'", "c")));
        assert_eq!(split_key_value("\"a\"  :"), Some(("\"a\"", "")));
        assert_eq!(split_key_value("\"a\" :c"), None);
        assert_eq!(split_key_value("\"a\" c: d"), None);
    }

    #[test]
    fn a_tag_or_an_anchor_may_stand_before_a_quoted_key() {
        assert_eq!(
            split_key_value("&x \"a: b\": 1"),
            Some(("&x \"a: b\"", "1"))
        );
        assert_eq!(split_key_value("!!str 'a' : 1"), Some(("!!str 'a'", "1")));
        // The quoted text is no key: its colon is inside the quotes.
        assert_eq!(split_key_value("!!str \"a: b\""), None);
        assert_eq!(split_key_value("!!str a: b"), Some(("!!str a", "b")));
    }

    #[test]
    fn skips_the_tags_and_anchors() {
        assert_eq!(skip_properties("&a !t \t\"x\""), "\"x\"");
        assert_eq!(skip_properties("!!str"), "!!str");
        assert_eq!(skip_properties("x &a"), "x &a");
        assert_eq!(skip_properties("&a"), "&a");
        assert_eq!(skip_properties(""), "");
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
        assert_eq!(unquote(r#""a\nb\\n""#).unwrap(), "a\nb\\n");
        assert_eq!(unquote(r#""\t\r\0\/\ \"""#).unwrap(), "\t\r\0/ \"");
        assert_eq!(unquote(r#""\x41\u00e9""#).unwrap(), "Aé");
        assert!(unquote(r#""\q""#).unwrap_err().contains("unknown escape"));
        assert!(unquote(r#""a\""#).unwrap_err().contains("lone backslash"));
        assert_eq!(unquote(r"'a\n''b'").unwrap(), "a\\n'b");
        assert_eq!(unquote(r"'\q'").unwrap(), "\\q");
        assert_eq!(unquote(r#""""#).unwrap(), "");
        assert_eq!(key_text(r#""a\nb""#).unwrap(), "a\nb");
        assert_eq!(key_text(r"'a\nb'").unwrap(), "a\\nb");
        assert_eq!(key_text("plain").unwrap(), "plain");
        assert_eq!(key_text(r#""a"b"#).unwrap(), r#""a"b"#);
        assert!(key_text(r#""\q""#).is_err());
    }

    #[test]
    fn reads_the_kinds_of_scalar() {
        assert_eq!(parse("~").unwrap(), Value::Null);
        assert_eq!(parse("TRUE").unwrap(), Value::Bool(true));
        assert_eq!(parse("False").unwrap(), Value::Bool(false));
        assert_eq!(parse("-3").unwrap(), Value::from(-3));
        assert_eq!(parse("'3'").unwrap(), Value::from("3"));
        assert_eq!(parse("\"a\" b").unwrap(), Value::from("\"a\" b"));
        assert_eq!(parse("\"").unwrap(), Value::from("\""));
        assert_eq!(parse("yes").unwrap(), Value::from("yes"));
        assert!(parse(r#""\q""#).is_err());
    }
}
