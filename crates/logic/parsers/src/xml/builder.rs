//! Writes a JSON value as XML, indented by two spaces.

use serde_json::{Map, Value};

use crate::limits;

/// Each key of a root object is a root element. Any other root writes nothing.
/// The output is bounded: it is refused past `limits`' size, even when the last
/// element is the one that crosses it.
pub(super) fn build(root: &Value) -> Result<String, String> {
    let mut out = String::new();
    if let Value::Object(map) = root {
        for (tag, value) in map {
            element(&mut out, tag, value, 0)?;
        }
    }
    limits::check_output(out.len())?;
    Ok(out)
}

/// An array is one element per item, all with the same tag.
fn element(out: &mut String, tag: &str, value: &Value, depth: usize) -> Result<(), String> {
    limits::check_output(out.len())?;
    match value {
        Value::Object(map) => object_element(out, tag, map, depth)?,
        Value::Array(items) => {
            for item in items {
                element(out, tag, item, depth)?;
            }
        }
        _ => {
            open_tag(out, tag, depth);
            out.push('>');
            out.push_str(&encode_entities(&value_to_text(value)));
            close_tag(out, tag);
        }
    }
    Ok(())
}

/// `@_` keys are attributes, `#text` is the text, and the other keys are
/// child elements.
fn object_element(
    out: &mut String,
    tag: &str,
    map: &Map<String, Value>,
    depth: usize,
) -> Result<(), String> {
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
        return Ok(());
    }
    out.push('>');

    // `#text` is written as it is, with no entities.
    if children.is_empty() {
        out.extend(text);
    } else {
        out.push('\n');
        for (child_tag, child) in children {
            element(out, child_tag, child, depth + 1)?;
        }
        if let Some(text) = text {
            out.push_str(&indent(depth + 1));
            out.push_str(&text);
            out.push('\n');
        }
        out.push_str(&indent(depth));
    }
    close_tag(out, tag);
    Ok(())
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

    /// A key of 1 MiB, written for each of the `items` of an array under it.
    fn under_a_long_key(items: usize, item: &str, wrap: &str) -> String {
        let key = "k".repeat(1 << 20);
        let run = vec![item; items].join(",");
        wrap.replace("KEY", &key).replace("RUN", &run)
    }

    const TOO_LARGE: &str = "Output is too large (more than 64 MiB)";

    #[test]
    fn a_long_key_over_a_long_array_is_refused_not_written() {
        // 1 MiB of input, and the key twice for each of its items: ~140 MiB.
        let json = under_a_long_key(70, "1", r#"{"KEY":[RUN]}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn a_long_key_over_many_empty_objects_is_refused() {
        let json = under_a_long_key(70, "{}", r#"{"KEY":[RUN]}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn the_same_in_a_child_element_is_refused() {
        let json = under_a_long_key(70, "1", r#"{"a":{"KEY":[RUN]}}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn the_same_in_nested_arrays_is_refused() {
        let json = under_a_long_key(35, "[1,1]", r#"{"KEY":[RUN]}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn the_element_that_crosses_the_limit_is_refused_too() {
        // 32 items of 2 MiB and a bit are 64 MiB and a few bytes: each one
        // starts under the limit, and only the last one ends over it.
        let json = under_a_long_key(32, "1", r#"{"KEY":[RUN]}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
        let json = under_a_long_key(31, "1", r#"{"KEY":[RUN]}"#);
        assert!(json_to_xml(&json).is_ok());
    }

    #[test]
    fn output_under_the_limit_is_written_whole() {
        // 20 items of 2 MiB and a bit.
        let json = under_a_long_key(20, "1", r#"{"KEY":[RUN]}"#);
        let xml = json_to_xml(&json).unwrap();
        assert_eq!(xml.len(), 20 * (2 * (1 << 20) + "<>1</>\n".len()));
    }

    #[test]
    fn one_huge_expanding_scalar_is_refused() {
        // 12 MiB of `'` is 72 MiB as `&apos;`.
        let json = format!(r#"{{"a":"{}"}}"#, "'".repeat(12 << 20));
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn a_huge_expanding_attribute_is_refused() {
        let json = format!(r#"{{"a":{{"@_x":"{}"}}}}"#, "<".repeat(20 << 20));
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn a_text_that_fills_the_limit_is_written_and_one_over_is_not() {
        // `<a>` + text + `</a>\n` is 8 bytes around the text.
        let fits = 64 * 1024 * 1024 - 8;
        let json = format!(r#"{{"a":"{}"}}"#, "x".repeat(fits));
        assert_eq!(json_to_xml(&json).unwrap().len(), 64 * 1024 * 1024);
        let json = format!(r#"{{"a":"{}"}}"#, "x".repeat(fits + 1));
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn entities_are_encoded_and_a_small_document_is_written_as_before() {
        assert_eq!(
            json_to_xml(r##"{"a":{"@_t":"&<>\"'","#text":"q"},"b":"é&<>\"'"}"##).unwrap(),
            "<a t=\"&amp;&lt;&gt;&quot;&apos;\">q</a>\n<b>é&amp;&lt;&gt;&quot;&apos;</b>\n"
        );
    }
}
