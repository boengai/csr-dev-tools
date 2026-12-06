//! Reads YAML: block maps and sequences by their indentation, and inline flow
//! collections. It holds one document. Where it meets something it does not
//! read, it refuses with a reason, and never answers with less than the source
//! held (#709).

mod block;
mod block_scalar;
mod document;
mod flow;
mod lines;
mod misread;
mod scalar;

use serde_json::Value;

use document::{
    check_tail, declares_tags, ends_document, first_line, is_document_marker,
    only_blank_or_comments, skip_directives, skip_leading_markers, snippet,
};

pub(super) fn yaml_to_value(input: &str) -> Result<Value, String> {
    // A bare CR ends a line as CRLF does; `split_inclusive('\n')` would not.
    let normalized;
    let input = if input.contains('\r') {
        normalized = input.replace("\r\n", "\n").replace('\r', "\n");
        normalized.as_str()
    } else {
        input
    };
    if input.trim().is_empty() {
        return Err("Empty input".into());
    }
    // Only the start is trimmed: a final block scalar's trailing spaces and
    // blank lines are its text.
    let trimmed = input.trim_start();

    // `%YAML` and `%TAG` directives belong to the `---` after them, and are not
    // part of the document.
    let source = skip_directives(trimmed);
    let directives = trimmed
        .get(..trimmed.len() - source.len())
        .unwrap_or_default();
    if declares_tags(directives) {
        return Err("a %TAG directive is not supported".into());
    }
    let lines = lines::read(source);
    if lines.is_empty() {
        return Ok(Value::Null);
    }

    // A document that starts like a flow collection is one, after any comment
    // lines and one `---`.
    let document = skip_leading_markers(source, 1);
    if let Some(empty) = empty_document(source, document)? {
        return Ok(empty);
    }
    if document.starts_with(['[', '{']) {
        return flow::parse_document(document);
    }
    block_document(&lines)
}

/// A second `---` ends an empty first document: the value is null, and nothing
/// may follow it, or that would be dropped. This holds for `---\n--- [1]` and
/// `---\n---\na: 1` too. The second marker must start its line: an indented
/// `---` is a scalar.
fn empty_document(source: &str, document: &str) -> Result<Option<Value>, String> {
    let skipped_a_marker = skip_leading_markers(source, 0).len() != document.len();
    let before = source
        .get(..source.len() - document.len())
        .unwrap_or_default();
    let unindented = before.is_empty() || before.ends_with(['\n', '\r']);
    let line = first_line(document);
    if !(skipped_a_marker && unindented && line.starts_with("---") && ends_document(line)) {
        return Ok(None);
    }
    let after = document.get(line.len()..).unwrap_or_default();
    check_tail(line, only_blank_or_comments(after))?;
    Ok(Some(Value::Null))
}

/// The document of `lines`: after a `---` that starts it, and up to the marker
/// that ends it.
fn block_document(lines: &[lines::Line<'_>]) -> Result<Value, String> {
    let mut body = lines;
    if let Some((_, after)) = body.split_first().filter(|(first, _)| {
        first.indent == 0 && first.content.starts_with("---") && is_document_marker(first.content)
    }) {
        body = after;
    }
    if let Some(end) = body
        .iter()
        .position(|line| line.indent == 0 && ends_document(line.content))
    {
        let marker = body.get(end).map_or("", |line| line.content);
        check_tail(marker, end + 1 == body.len())?;
        body = body.get(..end).unwrap_or_default();
    }
    let Some(first) = body.first() else {
        return Ok(Value::Null);
    };

    let (value, end) = block::parse(body, 0, 0)?;
    match body.get(end) {
        None => Ok(value),
        Some(_) if first.content.starts_with('%') => Err(format!(
            "a directive must be followed by a `---` line: {}",
            snippet(first.content)
        )),
        Some(stopped) => Err(format!(
            "this reader cannot read {}",
            snippet(stopped.content)
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            read("text: |\n  line one\n  line two\n").as_deref(),
            Ok(r#"{"text":"line one\nline two\n"}"#)
        );
        // A scalar that ends the input with no line break has none.
        assert_eq!(
            read("text: |\n  line one\n  line two").as_deref(),
            Ok(r#"{"text":"line one\nline two"}"#)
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
