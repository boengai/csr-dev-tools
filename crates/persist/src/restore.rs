//! ADR-0030's rule, as React's `restoreJson` has it: a stored value is laid
//! over its default, part by part.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The value `stored` restores to, with the bag a write then goes over:
/// `stored` as restored, or the default when there is nothing to restore.
pub(crate) fn restore<T: Serialize + DeserializeOwned + Default>(
    stored: Option<Value>,
) -> (T, Value) {
    let default = serde_json::to_value(T::default()).unwrap_or_default();
    let decodes = |bag| T::deserialize::<Value>(bag).is_ok();
    stored
        .and_then(|stored| keep_decodable(lay_over(stored, &default), Some(&default), &decodes))
        .and_then(|bag| Some((T::deserialize(&bag).ok()?, bag)))
        .unwrap_or_else(|| (T::default(), default))
}

/// A number also accepts text: `indent` is saved as `2` or `'tab'`, and a
/// Generator reports a bad number itself.
fn fits(stored: &Value, default: &Value) -> bool {
    std::mem::discriminant(stored) == std::mem::discriminant(default)
        || (default.is_number() && stored.is_string())
}

/// A part of the wrong kind takes its default. A bag keeps its stored keys in
/// their order, those the default does not name included, and gains the ones
/// it lacks. A list drops the items that differ from the default's first one,
/// and an empty default list is a list of text.
pub(crate) fn lay_over(stored: Value, default: &Value) -> Value {
    if !fits(&stored, default) {
        return default.clone();
    }
    match (stored, default) {
        (Value::Array(items), Value::Array(default)) => {
            let text = Value::String(String::new());
            let item = default
                .first()
                .filter(|item| !item.is_null())
                .unwrap_or(&text);
            let items = items.into_iter().filter(|stored| fits(stored, item));
            Value::Array(items.map(|stored| lay_over(stored, item)).collect())
        }
        (Value::Object(mut stored), Value::Object(default)) => {
            for (name, default) in default {
                match stored.get_mut(name) {
                    Some(part) => *part = lay_over(part.take(), default),
                    None => {
                        stored.insert(name.clone(), default.clone());
                    }
                }
            }
            Value::Object(stored)
        }
        (stored, _) => stored,
    }
}

/// Strict by type (ADR-0032 decision 4). `decodes` says whether the bag's type
/// takes it with `part` in this place and every other part at its default. A
/// part it does not take is repaired part by part: each bad one takes its
/// default, or is dropped where it has none, as a bad list item or optional
/// field is. `None`: `part` as a whole must take its default.
fn keep_decodable(
    part: Value,
    default: Option<&Value>,
    decodes: &dyn Fn(Value) -> bool,
) -> Option<Value> {
    if decodes(part.clone()) {
        return Some(part);
    }
    let repaired = match (part, default) {
        (Value::Object(fields), Some(Value::Object(default))) => {
            let fields = fields.into_iter().filter_map(|(name, field)| {
                let own = default.get(&name);
                let alone = |field| {
                    let mut bag = default.clone();
                    bag.insert(name.clone(), field);
                    decodes(Value::Object(bag))
                };
                let field = keep_decodable(field, own, &alone).or_else(|| own.cloned());
                field.map(|field| (name, field))
            });
            Value::Object(fields.collect())
        }
        (Value::Array(items), default) => {
            let own = default.and_then(|default| default.get(0));
            let alone = |item| decodes(Value::Array(vec![item]));
            let items = items.into_iter();
            Value::Array(
                items
                    .filter_map(|item| keep_decodable(item, own, &alone))
                    .collect(),
            )
        }
        _ => return None,
    };
    decodes(repaired.clone()).then_some(repaired)
}
