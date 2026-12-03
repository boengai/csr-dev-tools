use serde_json::Value;

use crate::limits;

pub fn json_to_xml(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }

    let value: Value = serde_json::from_str(trimmed)
        .map_err(|e| e.to_string())?;

    let mut output = String::new();
    build_value(&value, &mut output, 0, None)?;
    limits::check_output(output.len())?;
    Ok(output)
}

/// The output is bounded: each element checks the size so far before it writes,
/// and `json_to_xml` checks the whole once more, so a document is refused even
/// when its last element is the one that crosses the limit.
fn build_value(
    value: &Value,
    out: &mut String,
    depth: usize,
    tag: Option<&str>,
) -> Result<(), String> {
    limits::check_output(out.len())?;
    match value {
        Value::Object(map) => {
            if let Some(tag_name) = tag {
                // Collect attributes and children
                let mut attrs = Vec::new();
                let mut children = Vec::new();
                let mut text = None;

                for (k, v) in map {
                    if k.starts_with("@_") {
                        attrs.push((&k[2..], v));
                    } else if k == "#text" {
                        text = Some(v);
                    } else {
                        children.push((k.as_str(), v));
                    }
                }

                let indent = "  ".repeat(depth);
                out.push_str(&indent);
                out.push('<');
                out.push_str(tag_name);
                for (name, val) in &attrs {
                    out.push(' ');
                    out.push_str(name);
                    out.push_str("=\"");
                    out.push_str(&value_to_attr_string(val));
                    out.push('"');
                }

                if children.is_empty() && text.is_none() {
                    out.push_str("/>\n");
                    return Ok(());
                }

                out.push('>');

                if !children.is_empty() {
                    out.push('\n');
                    for (child_name, child_val) in &children {
                        build_value(child_val, out, depth + 1, Some(child_name))?;
                    }
                    if let Some(t) = text {
                        let indent_inner = "  ".repeat(depth + 1);
                        out.push_str(&indent_inner);
                        out.push_str(&value_to_text(t));
                        out.push('\n');
                    }
                    out.push_str(&indent);
                } else if let Some(t) = text {
                    out.push_str(&value_to_text(t));
                }

                out.push_str("</");
                out.push_str(tag_name);
                out.push_str(">\n");
            } else {
                // Top-level object: iterate keys as root elements
                for (k, v) in map {
                    build_value(v, out, depth, Some(k))?;
                }
            }
        }
        Value::Array(arr) => {
            if let Some(tag_name) = tag {
                for item in arr {
                    build_value(item, out, depth, Some(tag_name))?;
                }
            }
        }
        _ => {
            if let Some(tag_name) = tag {
                let indent = "  ".repeat(depth);
                out.push_str(&indent);
                out.push('<');
                out.push_str(tag_name);
                out.push('>');
                out.push_str(&encode_xml_entities(&value_to_text(value)));
                out.push_str("</");
                out.push_str(tag_name);
                out.push_str(">\n");
            }
        }
    }
    Ok(())
}

fn value_to_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "".into(),
        _ => serde_json::to_string(v).unwrap_or_default(),
    }
}

fn value_to_attr_string(v: &Value) -> String {
    match v {
        Value::String(s) => encode_xml_entities(s),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => encode_xml_entities(&serde_json::to_string(v).unwrap_or_default()),
    }
}

fn encode_xml_entities(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_json_to_xml() {
        let result = json_to_xml(r#"{"root":{"name":"John","age":30}}"#).unwrap();
        assert!(result.contains("<name>John</name>"));
        assert!(result.contains("<age>30</age>"));
    }

    #[test]
    fn empty_input() {
        assert_eq!(json_to_xml("").unwrap_err(), "Empty input");
    }

    #[test]
    fn invalid_json() {
        assert!(json_to_xml("{invalid}").is_err());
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
    fn the_same_key_in_a_child_element_is_refused() {
        let json = under_a_long_key(70, "1", r#"{"a":{"KEY":[RUN]}}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn the_same_key_over_nested_arrays_is_refused() {
        let json = under_a_long_key(35, "[1,1]", r#"{"KEY":[RUN]}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn the_element_that_crosses_the_limit_is_refused_too() {
        // An item is a key twice and `<>1</>\n`: a little over 2 MiB. 31 of
        // them are under 64 MiB; with the 32nd, only the last one ends over it.
        let json = under_a_long_key(32, "1", r#"{"KEY":[RUN]}"#);
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
        let json = under_a_long_key(31, "1", r#"{"KEY":[RUN]}"#);
        assert!(json_to_xml(&json).is_ok());
    }

    #[test]
    fn output_under_the_limit_is_written_whole() {
        let json = under_a_long_key(20, "1", r#"{"KEY":[RUN]}"#);
        let xml = json_to_xml(&json).unwrap();
        assert_eq!(xml.len(), 20 * (2 * (1 << 20) + "<>1</>\n".len()));
    }

    #[test]
    fn a_small_document_is_written_as_before() {
        assert_eq!(
            json_to_xml(r##"{"a":{"@_id":"1","b":[1,{}],"#text":"t"}}"##).unwrap(),
            "<a id=\"1\">\n  <b>1</b>\n  <b/>\n  t\n</a>\n"
        );
    }
}
