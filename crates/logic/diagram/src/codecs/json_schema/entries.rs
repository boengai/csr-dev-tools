//! What JavaScript does with a value that the parser reads as an object.

use serde_json::Value;

use crate::geometry::js_number;

/// `!!value`.
pub(super) fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// An array index: a whole number of up to 32 bits that is not the last one,
/// written without a leading zero.
fn array_index(key: &str) -> Option<u32> {
    let index: u32 = key.parse().ok()?;
    (index != u32::MAX && index.to_string() == key).then_some(index)
}

/// `Object.entries`: an array's items by their index, and an object's
/// properties with the array indexes first, in ascending order, and then the
/// rest in the order they were written. Any other value has none that matter
/// (the entries of a string are its letters, which no parser here reads).
pub(super) fn entries(value: &Value) -> Vec<(String, &Value)> {
    match value {
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(at, item)| (at.to_string(), item))
            .collect(),
        Value::Object(map) => {
            let (mut indexed, named): (Vec<_>, Vec<_>) =
                map.iter().partition(|(key, _)| array_index(key).is_some());
            indexed.sort_by_key(|(key, _)| array_index(key));
            indexed
                .into_iter()
                .chain(named)
                .map(|(key, item)| (key.clone(), item))
                .collect()
        }
        _ => Vec::new(),
    }
}

/// `value[key]` where the value may be anything: an object's property, and
/// nothing for the rest (an array has no `required`, a `type` or a `$ref`).
pub(super) fn property<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object()?.get(key)
}

/// The text a value has as a property key (`String(value)`): what `main` looks
/// a `type` up by. An array is its items joined by commas, an empty one for a
/// `null`; an object is `[object Object]`, unless it has a `toString` of its
/// own, which is not a function and leaves nothing to convert it with.
pub(super) fn key_text(value: &Value) -> Result<String, String> {
    Ok(match value {
        Value::Null => String::new(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => js_number(number.as_f64().unwrap_or(0.0)),
        Value::String(text) => text.clone(),
        Value::Array(items) => {
            let parts: Result<Vec<String>, String> = items.iter().map(key_text).collect();
            parts?.join(",")
        }
        Value::Object(map) if map.contains_key("toString") => {
            return Err("Cannot convert object to primitive value".to_owned());
        }
        Value::Object(_) => "[object Object]".to_owned(),
    })
}
