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
        .map(|stored| keep_or_default(lay_over(stored, &default), &default, &decodes))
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
/// field is. A list that may not lose an item is repaired in place instead
/// ([`repair_in_place`]). `None`: `part` as a whole must take its default.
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
                let field = match own {
                    Some(own) => Some(keep_or_default(field, own, &alone)),
                    None => keep_decodable(field, None, &alone),
                };
                field.map(|field| (name, field))
            });
            Value::Object(fields.collect())
        }
        (Value::Array(items), default) => {
            let own = default.and_then(|default| default.get(0));
            let alone = |item| decodes(Value::Array(vec![item]));
            let kept = items.clone().into_iter();
            let kept = kept.filter_map(|item| keep_decodable(item, own, &alone));
            let shorter = Value::Array(kept.collect());
            if decodes(shorter.clone()) {
                shorter
            } else {
                repair_in_place(items, default?.as_array()?, decodes)?
            }
        }
        _ => return None,
    };
    decodes(repaired.clone()).then_some(repaired)
}

/// A tuple or an array of a set length takes no list of one, and none shorter.
/// So each item is judged in its place among the default's others, and a bad
/// one takes the default's item there. `None` unless both lists are as long.
fn repair_in_place(
    items: Vec<Value>,
    default: &[Value],
    decodes: &dyn Fn(Value) -> bool,
) -> Option<Value> {
    if items.len() != default.len() {
        return None;
    }
    let items = items.into_iter().zip(default).enumerate();
    let items = items.map(|(place, (item, own))| {
        let among = |item| {
            let mut list = default.to_vec();
            if let Some(slot) = list.get_mut(place) {
                *slot = item;
            }
            decodes(Value::Array(list))
        };
        keep_or_default(item, own, &among)
    });
    Some(Value::Array(items.collect()))
}

/// `part` as [`keep_decodable`] repairs it, for a place that has a default to
/// fall back to.
fn keep_or_default(part: Value, default: &Value, decodes: &dyn Fn(Value) -> bool) -> Value {
    keep_decodable(part.clone(), Some(default), decodes)
        .unwrap_or_else(|| reset(part, default, decodes))
}

/// `default` in place of `stored`, which was laid over it. A bag keeps its
/// stored order and, at every depth, the fields the default does not name, as
/// React's `{ ...fields, ...declared }` does. The type may still name one, an
/// optional field: it stays only if the bag decodes with it.
fn reset(stored: Value, default: &Value, decodes: &dyn Fn(Value) -> bool) -> Value {
    let (Value::Object(stored), Value::Object(default)) = (stored, default) else {
        return default.clone();
    };
    let mut bag = default.clone();
    for (name, part) in &stored {
        let alone = |part| {
            let mut with = bag.clone();
            with.insert(name.clone(), part);
            decodes(Value::Object(with))
        };
        let part = match default.get(name) {
            Some(own) => reset(part.clone(), own, &alone),
            None => part.clone(),
        };
        if alone(part.clone()) {
            bag.insert(name.clone(), part);
        }
    }
    let kept = stored.into_iter();
    Value::Object(
        kept.filter_map(|(name, _)| bag.remove_entry(&name))
            .collect(),
    )
}
