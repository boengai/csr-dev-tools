//! What a document holds, counted without recursion.

use serde_json::Value;

/// What a long string costs to check beyond its one node: a pattern, a format
/// or a length reads it all, and a schema may hold a pattern at every node, so
/// a string counts one more node for each this many bytes.
const STRING_BYTES_PER_NODE: usize = 8;

/// The values in a document, itself and every member and item below it, and
/// for a string one more for each [`STRING_BYTES_PER_NODE`] bytes.
pub(crate) fn nodes(document: &Value) -> u64 {
    let mut count = 0_u64;
    let mut pending = vec![document];
    while let Some(value) = pending.pop() {
        count += 1;
        match value {
            Value::Array(items) => pending.extend(items),
            Value::Object(members) => {
                // A name is read whole by `propertyNames` and `patternProperties`.
                count += members
                    .keys()
                    .map(|name| (name.len() / STRING_BYTES_PER_NODE) as u64)
                    .sum::<u64>();
                pending.extend(members.values());
            }
            Value::String(text) => count += (text.len() / STRING_BYTES_PER_NODE) as u64,
            _ => {}
        }
    }
    count
}

/// How many levels of arrays and objects a document nests, itself the first.
pub(crate) fn depth(document: &Value) -> usize {
    let mut deepest = 0;
    let mut pending = vec![(document, 1_usize)];
    while let Some((value, level)) = pending.pop() {
        deepest = deepest.max(level);
        match value {
            Value::Array(items) => pending.extend(items.iter().map(|item| (item, level + 1))),
            Value::Object(members) => {
                pending.extend(members.values().map(|item| (item, level + 1)));
            }
            _ => {}
        }
    }
    deepest
}

/// Whether `schema` has a member named one of `names` anywhere in it.
pub(crate) fn mentions(schema: &Value, names: &[&str]) -> bool {
    let mut pending = vec![schema];
    while let Some(value) = pending.pop() {
        match value {
            Value::Array(items) => pending.extend(items),
            Value::Object(members) => {
                if members.keys().any(|name| names.contains(&name.as_str())) {
                    return true;
                }
                pending.extend(members.values());
            }
            _ => {}
        }
    }
    false
}
