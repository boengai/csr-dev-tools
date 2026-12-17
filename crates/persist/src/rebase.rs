//! A write lays what changed over what storage held, as React's
//! `{ ...bag, ...partial }` does: keys keep their order, and the fields the
//! type does not name stay.

use serde_json::{Map, Value};

/// `stored` with the change from `was` to `now`, both as the type serializes
/// them. A part that did not change stays exactly as stored. A list that did
/// is written as it is now.
pub(crate) fn rebase(stored: Value, was: &Value, now: Value) -> Value {
    if *was == now {
        return stored;
    }
    match (stored, was, now) {
        (Value::Object(stored), Value::Object(was), Value::Object(mut now)) => {
            let mut bag = Map::new();
            for (name, part) in stored {
                let part = match (now.shift_remove(&name), was.get(&name)) {
                    (Some(now), Some(was)) => rebase(part, was, now),
                    (Some(now), None) => now,
                    // The type never named it.
                    (None, None) => part,
                    // An optional field the value no longer has.
                    (None, Some(_)) => continue,
                };
                bag.insert(name, part);
            }
            bag.extend(now);
            Value::Object(bag)
        }
        (_, _, now) => now,
    }
}
