//! Flow collections, `[a, b]` and `{a: 1}`.

use serde_json::{Map, Value};

use super::scalar;
use crate::cursor::Cursor;

/// Reads the value that `text` starts with, and drops the rest.
pub(super) fn parse(text: &str) -> Result<Value, String> {
    value(&mut Cursor::new(text))
}

fn value(cursor: &mut Cursor<'_>) -> Result<Value, String> {
    cursor.skip_whitespace();
    if cursor.eat("[") {
        sequence(cursor)
    } else if cursor.eat("{") {
        map(cursor)
    } else {
        scalar::parse(cursor.take_until(|c| matches!(c, ',' | ']' | '}')).trim())
    }
}

/// The comma-separated entries up to `close`, which `read` reads one at a time.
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
    }
}

fn sequence(cursor: &mut Cursor<'_>) -> Result<Value, String> {
    let mut items = Vec::new();
    entries(cursor, "]", |cursor| {
        items.push(value(cursor)?);
        Ok(())
    })?;
    Ok(Value::Array(items))
}

fn map(cursor: &mut Cursor<'_>) -> Result<Value, String> {
    let mut map = Map::new();
    entries(cursor, "}", |cursor| {
        let key = key(cursor)?;
        if !cursor.eat(":") {
            return Err("Expected ':' in flow map".into());
        }
        map.insert(key, value(cursor)?);
        Ok(())
    })?;
    Ok(Value::Object(map))
}

/// A key is taken as it is, quotes included.
fn key(cursor: &mut Cursor<'_>) -> Result<String, String> {
    let key = cursor
        .take_until(|c| matches!(c, ':' | ',' | '}' | ']'))
        .trim();
    if key.is_empty() {
        return Err("Empty key in flow map".into());
    }
    Ok(key.to_string())
}
