//! Reads one XML element, and everything in it, into a JSON value.

use serde_json::{Map, Value};

use crate::cursor::Cursor;
use crate::{json, limits};

pub(super) fn parse(input: &str) -> Result<Value, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty input".into());
    }
    let mut cursor = Cursor::new(trimmed);

    // The XML declaration, <?xml ... ?>
    if cursor.starts_with("<?") {
        cursor
            .take_through("?>")
            .ok_or("Unterminated processing instruction")?;
    }
    skip_comments_and_whitespace(&mut cursor);

    let (name, value) = element(&mut cursor, 0)?;
    Ok(Value::Object(Map::from_iter([(name, value)])))
}

/// An unterminated comment is left where it is.
fn skip_comments_and_whitespace(cursor: &mut Cursor<'_>) {
    cursor.skip_whitespace();
    while cursor.starts_with("<!--") {
        let Some(_) = cursor.take_through("-->") else {
            return;
        };
        cursor.skip_whitespace();
    }
}

/// An element, `depth` deep in the elements that enclose it, which is bounded.
fn element(cursor: &mut Cursor<'_>, depth: usize) -> Result<(String, Value), String> {
    let depth = depth + 1;
    limits::check_depth(depth)?;
    if !cursor.eat("<") {
        return Err(format!("Expected '<', found {:?}", cursor.peek()));
    }
    let tag = name(cursor)?;
    let attributes = attributes(cursor)?;

    if cursor.eat("/>") {
        let value = if attributes.is_empty() {
            Value::String(String::new())
        } else {
            Value::Object(attributes.into_iter().collect())
        };
        return Ok((tag, value));
    }
    if !cursor.eat(">") {
        return Err(format!("Expected '>' in tag <{tag}>"));
    }

    let (children, text) = content(cursor, &tag, depth)?;
    Ok((tag, element_value(attributes, children, &text)))
}

/// The children and the text of `<tag>`, up to and past its closing tag.
fn content(
    cursor: &mut Cursor<'_>,
    tag: &str,
    depth: usize,
) -> Result<(Map<String, Value>, String), String> {
    let mut children = Map::new();
    let mut text = String::new();
    loop {
        skip_comments_and_whitespace(cursor);

        if cursor.eat("</") {
            closing_tag(cursor, tag)?;
            return Ok((children, text));
        } else if cursor.eat("<![CDATA[") {
            text.push_str(cursor.take_through("]]>").ok_or("Expected ']]>'")?);
        } else if cursor.starts_with("<") {
            let (child_name, child_value) = element(cursor, depth)?;
            add_child(&mut children, child_name, child_value);
        } else {
            let raw = cursor.take_until(|c| c == '<');
            if raw.is_empty() {
                return Err(format!("Unclosed tag <{tag}>"));
            }
            text.push_str(&decode_entities(raw));
        }
    }
}

fn closing_tag(cursor: &mut Cursor<'_>, tag: &str) -> Result<(), String> {
    let close = name(cursor)?;
    cursor.skip_whitespace();
    if !cursor.eat(">") {
        return Err(format!("Expected '>' in closing tag </{close}>"));
    }
    if close != tag {
        return Err(format!(
            "Mismatched closing tag: expected </{tag}>, found </{close}>"
        ));
    }
    Ok(())
}

/// Siblings with the same name become an array.
fn add_child(children: &mut Map<String, Value>, name: String, value: Value) {
    // `remove` moves the last key into the removed one's place, and the output
    // keeps that order.
    let value = match children.remove(&name) {
        None => value,
        Some(Value::Array(mut siblings)) => {
            siblings.push(value);
            Value::Array(siblings)
        }
        Some(sibling) => Value::Array(vec![sibling, value]),
    };
    children.insert(name, value);
}

/// A text-only element is its text; any other is an object, with its text
/// under `#text`.
fn element_value(
    attributes: Vec<(String, Value)>,
    children: Map<String, Value>,
    text: &str,
) -> Value {
    if attributes.is_empty() && children.is_empty() {
        return coerce_value(text);
    }
    let mut map: Map<String, Value> = attributes.into_iter().collect();
    map.extend(children);
    if !text.is_empty() {
        map.insert("#text".into(), coerce_value(text));
    }
    Value::Object(map)
}

fn name(cursor: &mut Cursor<'_>) -> Result<String, String> {
    let name =
        cursor.take_until(|c| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')));
    if name.is_empty() {
        return Err("Expected element/attribute name".into());
    }
    Ok(name.to_string())
}

/// The attributes, keyed `@_name`, and the whitespace after them.
fn attributes(cursor: &mut Cursor<'_>) -> Result<Vec<(String, Value)>, String> {
    let mut attributes = Vec::new();
    loop {
        cursor.skip_whitespace();
        if matches!(cursor.peek(), None | Some('>' | '/')) {
            return Ok(attributes);
        }
        let name = name(cursor)?;
        cursor.skip_whitespace();
        if !cursor.eat("=") {
            return Err(format!("Expected '=' after attribute {name}"));
        }
        cursor.skip_whitespace();
        let value = attribute_value(cursor)?;
        attributes.push((format!("@_{name}"), coerce_value(value)));
    }
}

fn attribute_value<'a>(cursor: &mut Cursor<'a>) -> Result<&'a str, String> {
    let quote = ["\"", "'"]
        .into_iter()
        .find(|quote| cursor.eat(quote))
        .ok_or("Expected quote for attribute value")?;
    cursor
        .take_through(quote)
        .ok_or_else(|| "Unterminated attribute value".into())
}

fn decode_entities(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn coerce_value(text: &str) -> Value {
    json::number(text).unwrap_or_else(|| match text {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => Value::String(text.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole result as compact JSON, so that key order counts too.
    fn read(input: &str) -> Result<String, String> {
        parse(input).map(|value| value.to_string())
    }

    #[test]
    fn simple_element() {
        assert_eq!(
            read("<root><name>John</name><age>30</age></root>").as_deref(),
            Ok(r#"{"root":{"name":"John","age":30}}"#)
        );
    }

    #[test]
    fn attributes() {
        assert_eq!(
            read("<item id=\"1\">test</item>").as_deref(),
            Ok(r##"{"item":{"@_id":1,"#text":"test"}}"##)
        );
    }

    #[test]
    fn empty_input() {
        assert_eq!(read(""), Err("Empty input".to_string()));
    }

    #[test]
    fn whitespace_input() {
        assert_eq!(read("   "), Err("Empty input".to_string()));
    }

    #[test]
    fn self_closing() {
        assert_eq!(
            read("<root><br/></root>").as_deref(),
            Ok(r#"{"root":{"br":""}}"#)
        );
    }

    #[test]
    fn xml_declaration_skipped() {
        assert_eq!(
            read("<?xml version=\"1.0\"?><root><a>1</a></root>").as_deref(),
            Ok(r#"{"root":{"a":1}}"#)
        );
    }

    #[test]
    fn mismatched_tags() {
        assert_eq!(
            read("<a></b>"),
            Err("Mismatched closing tag: expected </a>, found </b>".to_string())
        );
    }

    #[test]
    fn unclosed_tag() {
        assert_eq!(
            read("<root><unclosed>"),
            Err("Unclosed tag <unclosed>".to_string())
        );
    }
}
