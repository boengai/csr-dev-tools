//! Writes a JSON value as XML, indented by two spaces.

use serde_json::{Map, Value};

/// Each key of a root object is a root element. Any other root writes nothing.
pub(super) fn build(root: &Value) -> String {
    let mut out = String::new();
    if let Value::Object(map) = root {
        for (tag, value) in map {
            element(&mut out, tag, value, 0);
        }
    }
    out
}

/// An array is one element per item, all with the same tag.
fn element(out: &mut String, tag: &str, value: &Value, depth: usize) {
    match value {
        Value::Object(map) => object_element(out, tag, map, depth),
        Value::Array(items) => {
            for item in items {
                element(out, tag, item, depth);
            }
        }
        _ => {
            open_tag(out, tag, depth);
            out.push('>');
            out.push_str(&encode_entities(&value_to_text(value)));
            close_tag(out, tag);
        }
    }
}

/// `@_` keys are attributes, `#text` is the text, and the other keys are
/// child elements.
fn object_element(out: &mut String, tag: &str, map: &Map<String, Value>, depth: usize) {
    let mut children = Vec::new();
    let mut text = None;

    open_tag(out, tag, depth);
    for (key, value) in map {
        if let Some(name) = key.strip_prefix("@_") {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            out.push_str(&encode_entities(&attribute_text(value)));
            out.push('"');
        } else if key == "#text" {
            text = Some(value_to_text(value));
        } else {
            children.push((key, value));
        }
    }

    if children.is_empty() && text.is_none() {
        out.push_str("/>\n");
        return;
    }
    out.push('>');

    // `#text` is written as it is, with no entities.
    if children.is_empty() {
        out.extend(text);
    } else {
        out.push('\n');
        for (child_tag, child) in children {
            element(out, child_tag, child, depth + 1);
        }
        if let Some(text) = text {
            out.push_str(&indent(depth + 1));
            out.push_str(&text);
            out.push('\n');
        }
        out.push_str(&indent(depth));
    }
    close_tag(out, tag);
}

fn indent(depth: usize) -> String {
    "  ".repeat(depth)
}

fn open_tag(out: &mut String, tag: &str, depth: usize) {
    out.push_str(&indent(depth));
    out.push('<');
    out.push_str(tag);
}

fn close_tag(out: &mut String, tag: &str) {
    out.push_str("</");
    out.push_str(tag);
    out.push_str(">\n");
}

/// A string as it is, `null` as nothing, and anything else as compact JSON.
fn value_to_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        _ => value.to_string(),
    }
}

/// As [`value_to_text`], but `null` is written out.
fn attribute_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        _ => value.to_string(),
    }
}

fn encode_entities(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use crate::json_to_xml;

    #[test]
    fn simple_json_to_xml() {
        assert_eq!(
            json_to_xml(r#"{"root":{"name":"John","age":30}}"#).as_deref(),
            Ok("<root>\n  <name>John</name>\n  <age>30</age>\n</root>\n")
        );
    }

    #[test]
    fn empty_input() {
        assert_eq!(json_to_xml(""), Err("Empty input".to_string()));
    }

    #[test]
    fn invalid_json() {
        assert_eq!(
            json_to_xml("{invalid}"),
            Err("key must be a string at line 1 column 2".to_string())
        );
    }
}
