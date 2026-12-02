//! Reads YAML: block maps and sequences by their indentation, and inline flow
//! collections.

mod document;
mod flow;
mod scalar;

use serde_json::{Map, Value};

use crate::limits;
use document::{ends_document, first_line, skip_leading_markers};

pub(super) fn yaml_to_value(input: &str) -> Result<Value, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }

    let lines = lines(trimmed);
    if lines.is_empty() {
        return Ok(Value::Null);
    }

    // A document that starts like a flow collection is one, after any comment
    // lines and one `---`.
    let document = skip_leading_markers(trimmed, 1);
    // A second `---` ends an empty first document: the value is null, and the
    // documents after it are not this one's to return. This holds for
    // `---\n--- [1]` and `---\n---\na: 1` too. The second marker must start
    // its line: an indented `---` is a scalar.
    let skipped_a_marker = skip_leading_markers(trimmed, 0).len() != document.len();
    let unindented = trimmed
        .strip_suffix(document)
        .is_some_and(|before| before.is_empty() || before.ends_with(['\n', '\r']));
    let line = first_line(document);
    if skipped_a_marker && unindented && line.starts_with("---") && ends_document(line) {
        return Ok(Value::Null);
    }
    if document.starts_with(['[', '{']) {
        return flow::parse_document(document);
    }

    parse_block(&mut lines.as_slice(), 0)
}

struct Line<'a> {
    /// In bytes.
    indent: usize,
    text: &'a str,
}

impl<'a> Line<'a> {
    fn body(&self) -> &'a str {
        self.text.trim_start()
    }
}

/// The lines that are neither blank nor a comment. A comment after other text
/// is part of that text.
fn lines(input: &str) -> Vec<Line<'_>> {
    input
        .lines()
        .filter_map(|line| {
            let text = line.trim_end();
            let body = text.trim_start();
            if body.is_empty() || body.starts_with('#') {
                return None;
            }
            Some(Line {
                indent: text.len() - body.len(),
                text,
            })
        })
        .collect()
}

/// The text after a sequence item's dash.
fn sequence_item(body: &str) -> Option<&str> {
    if body == "-" {
        Some("")
    } else {
        body.strip_prefix("- ")
    }
}

fn looks_like_pair(text: &str) -> bool {
    text.contains(": ") || text.ends_with(':')
}

// Each function below takes the lines it reads off the front of `rest`.

// `depth` is how many blocks enclose the one being read, and it is bounded.

/// A sequence, a map or a lone scalar. No lines at all are `null`.
fn parse_block(rest: &mut &[Line<'_>], depth: usize) -> Result<Value, String> {
    limits::check_depth(depth)?;
    let Some((first, after)) = rest.split_first() else {
        return Ok(Value::Null);
    };
    let body = first.body();
    if sequence_item(body).is_some() {
        parse_sequence(rest, first.indent, depth)
    } else if looks_like_pair(body) {
        parse_map(rest, first.indent, depth)
    } else {
        *rest = after;
        Ok(scalar::parse(body))
    }
}

/// The block indented further than `indent`, or `null` if there is none.
fn nested_block(rest: &mut &[Line<'_>], indent: usize, depth: usize) -> Result<Value, String> {
    if rest.first().is_some_and(|line| line.indent > indent) {
        parse_block(rest, depth + 1)
    } else {
        Ok(Value::Null)
    }
}

/// The value of a pair that may have a nested block, but no block scalar or
/// flow collection.
fn plain_value(
    rest: &mut &[Line<'_>],
    value: &str,
    indent: usize,
    depth: usize,
) -> Result<Value, String> {
    if value.is_empty() {
        nested_block(rest, indent, depth)
    } else {
        Ok(scalar::parse(value))
    }
}

/// Reads the pairs at `indent`. Deeper lines that no value took are skipped.
fn parse_map(rest: &mut &[Line<'_>], indent: usize, depth: usize) -> Result<Value, String> {
    let mut map = Map::new();
    while let Some((line, after)) = rest.split_first() {
        if line.indent < indent {
            break;
        }
        if line.indent > indent {
            *rest = after;
            continue;
        }
        let Some((key, value)) = split_key_value(line.body()) else {
            break;
        };
        *rest = after;

        let value = value.trim();
        let value = match value {
            "|" | "|+" | "|-" => Value::String(block_scalar(rest, "\n")?),
            ">" | ">+" | ">-" => Value::String(block_scalar(rest, " ")?),
            _ if value.starts_with(['[', '{']) => flow::parse(value, depth + 1)?,
            _ => plain_value(rest, value, indent, depth)?,
        };
        map.insert(key.to_string(), value);
    }
    Ok(Value::Object(map))
}

/// Reads the items at `indent`. Deeper lines that no item took are skipped.
fn parse_sequence(rest: &mut &[Line<'_>], indent: usize, depth: usize) -> Result<Value, String> {
    let mut items = Vec::new();
    while let Some((line, after)) = rest.split_first() {
        if line.indent < indent {
            break;
        }
        if line.indent > indent {
            *rest = after;
            continue;
        }
        let Some(item) = sequence_item(line.body()) else {
            break;
        };
        *rest = after;

        let item = item.trim();
        items.push(if item.is_empty() {
            nested_block(rest, indent, depth)?
        } else if looks_like_pair(item) {
            item_map(rest, item, indent, depth)?
        } else {
            scalar::parse(item)
        });
    }
    Ok(Value::Array(items))
}

/// A map that starts on its item's dash line. It goes on with the pairs
/// indented at least two further than the dash.
fn item_map(
    rest: &mut &[Line<'_>],
    first: &str,
    indent: usize,
    depth: usize,
) -> Result<Value, String> {
    let mut map = Map::new();
    let (key, value) = split_key_value(first).unwrap_or((first, ""));
    map.insert(
        key.to_string(),
        plain_value(rest, value.trim(), indent, depth)?,
    );

    let pair_indent = indent + 2;
    while let Some((line, after)) = rest.split_first() {
        if line.indent < pair_indent {
            break;
        }
        let Some((key, value)) = split_key_value(line.body()) else {
            break;
        };
        *rest = after;
        map.insert(
            key.to_string(),
            plain_value(rest, value.trim(), pair_indent, depth)?,
        );
    }
    Ok(Value::Object(map))
}

/// The lines of a `|` or `>` scalar: all those indented at least as far as the
/// first, joined by `separator`. The chomping indicator is ignored, and the
/// text always ends in one newline.
fn block_scalar(rest: &mut &[Line<'_>], separator: &str) -> Result<String, String> {
    let block_indent = rest.first().map_or(0, |line| line.indent);
    let mut texts = Vec::new();
    while let Some((line, after)) = rest.split_first() {
        if line.indent < block_indent {
            break;
        }
        // A wide space in a later line's indentation can straddle the cut.
        let text = line
            .text
            .get(block_indent..)
            .ok_or("Block scalar indentation splits a character")?;
        texts.push(text);
        *rest = after;
    }
    Ok(texts.join(separator) + "\n")
}

fn split_key_value(text: &str) -> Option<(&str, &str)> {
    if let Some(quote) = text.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        let (key, after) = text.strip_prefix(quote)?.split_once(quote)?;
        return match after.strip_prefix(": ") {
            Some(value) => Some((key, value)),
            None => (after == ":").then_some((key, "")),
        };
    }
    if let Some(pair) = text.split_once(": ") {
        return Some(pair);
    }
    let key = text.strip_suffix(':').filter(|key| !key.is_empty())?;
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
        assert_eq!(split_key_value("\"a: b\": c"), Some(("a: b", "c")));
        assert_eq!(split_key_value("'é':"), Some(("é", "")));
        assert_eq!(split_key_value("\"a\" : c"), None);
        assert_eq!(split_key_value("\"a\":c"), None);
        assert_eq!(split_key_value("\"a: c"), None);
        assert_eq!(split_key_value("\""), None);
    }

    #[test]
    fn keeps_only_lines_with_content_and_counts_their_indent_in_bytes() {
        let read: Vec<(usize, &str)> = lines("a \n\n  # c\n\u{3000}b #d\r\n\t- e")
            .iter()
            .map(|line| (line.indent, line.text))
            .collect();
        assert_eq!(read, [(0, "a"), (3, "\u{3000}b #d"), (1, "\t- e")]);
    }

    /// The whole result as compact JSON, so that key order counts too.
    fn read(input: &str) -> Result<String, String> {
        yaml_to_value(input).map(|value| value.to_string())
    }

    #[test]
    fn simple_map() {
        assert_eq!(
            read("name: John\nage: 30").as_deref(),
            Ok(r#"{"name":"John","age":30}"#)
        );
    }

    #[test]
    fn nested_map() {
        assert_eq!(
            read("a:\n  b:\n    c: 1").as_deref(),
            Ok(r#"{"a":{"b":{"c":1}}}"#)
        );
    }

    #[test]
    fn sequence() {
        assert_eq!(
            read("items:\n  - 1\n  - 2\n  - 3").as_deref(),
            Ok(r#"{"items":[1,2,3]}"#)
        );
    }

    #[test]
    fn block_literal() {
        assert_eq!(
            read("text: |\n  line one\n  line two").as_deref(),
            Ok(r#"{"text":"line one\nline two\n"}"#)
        );
    }

    #[test]
    fn flow_sequence() {
        assert_eq!(
            read("items: [1, 2, 3]").as_deref(),
            Ok(r#"{"items":[1,2,3]}"#)
        );
    }

    #[test]
    fn empty_input() {
        assert_eq!(read(""), Err("Empty input".to_string()));
    }

    #[test]
    fn boolean_and_null() {
        assert_eq!(
            read("a: true\nb: false\nc: null").as_deref(),
            Ok(r#"{"a":true,"b":false,"c":null}"#)
        );
    }

    #[test]
    fn unicode() {
        assert_eq!(
            read("emoji: 🎉\ncjk: 日本語").as_deref(),
            Ok(r#"{"emoji":"🎉","cjk":"日本語"}"#)
        );
    }

    #[test]
    fn invalid_flow_sequence() {
        assert_eq!(
            read("key: [unclosed"),
            Err("Expected ',' or ']' in flow sequence".to_string())
        );
    }
}
