use serde_json::Value;
use std::borrow::Cow;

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

/// The output is bounded: every append checks the length it would bring the
/// text to before it writes, so the buffer never passes the limit, and one
/// element that expands a lot (a long string of `'`) is refused before its
/// escaped form is built.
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

                put_indent(out, depth)?;
                put(out, "<")?;
                put(out, tag_name)?;
                for (name, val) in &attrs {
                    put(out, " ")?;
                    put(out, name)?;
                    put(out, "=\"")?;
                    put_attr_value(out, val)?;
                    put(out, "\"")?;
                }

                if children.is_empty() && text.is_none() {
                    put(out, "/>\n")?;
                    return Ok(());
                }

                put(out, ">")?;

                if !children.is_empty() {
                    put(out, "\n")?;
                    for (child_name, child_val) in &children {
                        build_value(child_val, out, depth + 1, Some(child_name))?;
                    }
                    if let Some(t) = text {
                        put_indent(out, depth + 1)?;
                        put(out, &value_to_text(t))?;
                        put(out, "\n")?;
                    }
                    put_indent(out, depth)?;
                } else if let Some(t) = text {
                    put(out, &value_to_text(t))?;
                }

                put(out, "</")?;
                put(out, tag_name)?;
                put(out, ">\n")?;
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
                put_indent(out, depth)?;
                put(out, "<")?;
                put(out, tag_name)?;
                put(out, ">")?;
                put_escaped(out, &value_to_text(value))?;
                put(out, "</")?;
                put(out, tag_name)?;
                put(out, ">\n")?;
            }
        }
    }
    Ok(())
}

/// Appends `s`, or refuses when the text would pass the output limit.
fn put(out: &mut String, s: &str) -> Result<(), String> {
    limits::check_output(out.len().saturating_add(s.len()))?;
    out.push_str(s);
    Ok(())
}

fn put_indent(out: &mut String, depth: usize) -> Result<(), String> {
    limits::check_output(out.len().saturating_add(depth.saturating_mul(2)))?;
    for _ in 0..depth {
        out.push_str("  ");
    }
    Ok(())
}

fn value_to_text(v: &Value) -> Cow<'_, str> {
    match v {
        Value::String(s) => Cow::Borrowed(s),
        Value::Number(n) => Cow::Owned(n.to_string()),
        Value::Bool(b) => Cow::Owned(b.to_string()),
        Value::Null => Cow::Borrowed(""),
        _ => Cow::Owned(serde_json::to_string(v).unwrap_or_default()),
    }
}

fn put_attr_value(out: &mut String, v: &Value) -> Result<(), String> {
    match v {
        Value::String(s) => put_escaped(out, s),
        Value::Number(n) => put(out, &n.to_string()),
        Value::Bool(b) => put(out, &b.to_string()),
        _ => put_escaped(out, &serde_json::to_string(v).unwrap_or_default()),
    }
}

/// The entity a character is written as, if it has one.
fn entity(c: char) -> Option<&'static str> {
    match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        '\'' => Some("&apos;"),
        _ => None,
    }
}

/// Appends `s` with its XML entities encoded. The escaped length is counted
/// first, so a string that would pass the limit is refused without building it.
fn put_escaped(out: &mut String, s: &str) -> Result<(), String> {
    let len: usize = s
        .chars()
        .map(|c| entity(c).map_or(c.len_utf8(), str::len))
        .sum();
    limits::check_output(out.len().saturating_add(len))?;
    out.reserve(len);
    for c in s.chars() {
        match entity(c) {
            Some(e) => out.push_str(e),
            None => out.push(c),
        }
    }
    Ok(())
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

    #[test]
    fn one_huge_expanding_scalar_is_refused_before_it_is_escaped() {
        // 12 MiB of `'` is 72 MiB as `&apos;`: refused before any of it is written.
        let value = Value::String("'".repeat(12 << 20));
        let mut out = String::new();
        assert_eq!(
            build_value(&value, &mut out, 0, Some("a")),
            Err(TOO_LARGE.to_string())
        );
        assert!(
            out.capacity() < (1 << 20),
            "buffer grew to {}",
            out.capacity()
        );
        let json = format!(r#"{{"a":"{}"}}"#, "'".repeat(12 << 20));
        assert_eq!(json_to_xml(&json), Err(TOO_LARGE.to_string()));
    }

    #[test]
    fn a_huge_expanding_attribute_is_refused_before_it_is_escaped() {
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
    fn entities_are_encoded_as_before() {
        assert_eq!(
            json_to_xml(r##"{"a":{"@_t":"&<>\"'","#text":"q"},"b":"é&<>\"'"}"##).unwrap(),
            "<a t=\"&amp;&lt;&gt;&quot;&apos;\">q</a>\n<b>é&amp;&lt;&gt;&quot;&apos;</b>\n"
        );
    }
}
