//! Flow collections, `[a, b]` and `{a: 1}`.

use serde_json::{Map, Value};

use super::document::{check_tail, ends_document, first_line, only_blank_or_comments, snippet};
use super::scalar::{self, quoted_end, unquote};
use crate::cursor::Cursor;
use crate::limits;

// `depth` is how many collections enclose the one being read, and it is
// bounded.

/// The collection written after a key or a dash, `text`, with `depth` blocks
/// and collections around it. Only a comment, after a space, may follow it: any
/// other text would be dropped.
pub(super) fn parse_value(text: &str, depth: usize) -> Result<Value, String> {
    let mut cursor = Cursor::new(text);
    let collection = value(&mut cursor, depth)?;
    let before = cursor.rest().len();
    cursor.skip_whitespace();
    let rest = cursor.rest();
    if rest.is_empty() || (rest.starts_with('#') && rest.len() < before) {
        Ok(collection)
    } else {
        Err(format!(
            "unexpected text after a flow collection: {}",
            snippet(rest)
        ))
    }
}

/// Reads the collection that `document` starts with. Only whitespace and
/// comments may follow, up to a document marker: `---` starts the next document
/// and `...` ends this one, and what comes after either is refused, as this
/// reader holds one document. A marker counts only at the start of a line:
/// `[1]--- x` on one line is not a second document, and is reported rather than
/// dropped.
pub(super) fn parse_document(document: &str) -> Result<Value, String> {
    let mut cursor = Cursor::new(document);
    let result = value(&mut cursor, 0)?;
    loop {
        let before = cursor.rest();
        cursor.skip_whitespace();
        let rest = cursor.rest();
        let skipped = before.get(..before.len() - rest.len()).unwrap_or_default();
        let at_line_start = skipped.contains(['\n', '\r']);
        if rest.is_empty() {
            return Ok(result);
        }
        let line = first_line(rest);
        if at_line_start && ends_document(line) {
            let after = rest.get(line.len()..).unwrap_or_default();
            check_tail(line, only_blank_or_comments(after))?;
            return Ok(result);
        }
        if !line.starts_with('#') {
            return Err(format!(
                "Unexpected content after the flow collection: {:?}",
                line.trim_end()
            ));
        }
        cursor.take_until(|c| matches!(c, '\n' | '\r'));
    }
}

fn value(cursor: &mut Cursor<'_>, depth: usize) -> Result<Value, String> {
    cursor.skip_whitespace();
    if cursor.eat("[") {
        sequence(cursor, depth + 1)
    } else if cursor.eat("{") {
        map(cursor, depth + 1)
    } else if opens_a_quote(cursor) {
        Ok(scalar::parse(quoted(cursor)?))
    } else {
        Ok(scalar::parse(
            cursor.take_until(|c| matches!(c, ',' | ']' | '}')).trim(),
        ))
    }
}

fn opens_a_quote(cursor: &Cursor<'_>) -> bool {
    matches!(cursor.peek(), Some('"' | '\''))
}

/// The quoted scalar at the cursor, quotes included, so a comma or bracket
/// inside it is not read as the collection's.
fn quoted<'a>(cursor: &mut Cursor<'a>) -> Result<&'a str, String> {
    let rest = cursor.rest();
    let end = quoted_end(rest).ok_or("Unclosed quote in flow collection")?;
    let (text, after) = rest.split_at_checked(end).ok_or("Unclosed quote")?;
    *cursor = Cursor::new(after);
    Ok(text)
}

/// The comma-separated entries up to `close`, which `read` reads one at a time.
/// A comma may end the last entry.
fn entries<'a>(
    cursor: &mut Cursor<'a>,
    close: &str,
    mut read: impl FnMut(&mut Cursor<'a>) -> Result<(), String>,
) -> Result<(), String> {
    cursor.skip_whitespace();
    if cursor.eat(close) {
        return Ok(());
    }
    loop {
        read(cursor)?;
        cursor.skip_whitespace();
        if cursor.eat(close) {
            return Ok(());
        }
        // Not `if !`: a loop that goes on without a comma would never end.
        cursor.eat(",").then_some(()).ok_or_else(|| {
            let kind = if close == "]" { "sequence" } else { "map" };
            format!("Expected ',' or '{close}' in flow {kind}")
        })?;
        cursor.skip_whitespace();
        if cursor.eat(close) {
            return Ok(());
        }
    }
}

fn sequence(cursor: &mut Cursor<'_>, depth: usize) -> Result<Value, String> {
    limits::check_depth(depth)?;
    let mut items = Vec::new();
    entries(cursor, "]", |cursor| {
        items.push(value(cursor, depth)?);
        Ok(())
    })?;
    Ok(Value::Array(items))
}

fn map(cursor: &mut Cursor<'_>, depth: usize) -> Result<Value, String> {
    limits::check_depth(depth)?;
    let mut map = Map::new();
    entries(cursor, "}", |cursor| {
        let key = key(cursor)?;
        cursor.skip_whitespace();
        if !cursor.eat(":") {
            return Err("Expected ':' in flow map".into());
        }
        map.insert(key, value(cursor, depth)?);
        Ok(())
    })?;
    Ok(Value::Object(map))
}

/// A key is taken as it is, and a quoted one is decoded.
fn key(cursor: &mut Cursor<'_>) -> Result<String, String> {
    cursor.skip_whitespace();
    if opens_a_quote(cursor) {
        return Ok(unquote(quoted(cursor)?));
    }
    let key = cursor
        .take_until(|c| matches!(c, ':' | ',' | '}' | ']'))
        .trim();
    if key.is_empty() {
        return Err("Empty key in flow map".into());
    }
    Ok(key.to_string())
}
