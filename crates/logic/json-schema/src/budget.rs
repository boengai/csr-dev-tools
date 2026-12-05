//! How much checking a schema and some data ask for, worked out before any is
//! done. The engine collects errors by walking the schema once for every value
//! that reaches it, and a `$ref` walks its target again where it is used: a
//! definition that refers to the next one twice, forty times over, is a walk of
//! 2⁴⁰ steps for a value that conforms. Nothing in the engine can be stopped
//! once it runs, so a request past [`MAX_WORK`] is refused before it starts.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

/// The most schema nodes times data nodes that are checked: a few seconds of
/// work in the browser. A schema of 200 nodes may be checked against 2.5
/// million values. Both counts are upper bounds, since a `properties` keyword
/// reaches only the members that are there, so a request is refused only when
/// its worst case is far past anything a person pastes.
pub const MAX_WORK: u64 = 500_000_000;

/// The most that every violation is listed for. The engine builds each
/// violation it finds before it hands any over, and a request may find one for
/// each step of its work, so a larger request is only asked whether it is valid
/// and for its first violation.
pub const MAX_LISTED_WORK: u64 = 250_000;

/// Where the work is cut: what is listed in full, and what is done at all.
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    pub(crate) listed: u64,
    pub(crate) most: u64,
}

/// What the page does.
pub(crate) const LIMITS: Limits = Limits {
    listed: MAX_LISTED_WORK,
    most: MAX_WORK,
};

/// How much of a request is done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Work {
    /// All of it, listing every violation.
    List,
    /// The verdict and the first violation, which is built alone.
    First,
    /// None of it.
    Refuse,
}

/// How deep the expansion of a schema may go, `$ref` hops and nesting together,
/// before it is counted as too much.
const MAX_EXPANSION_DEPTH: usize = 1_000;

/// What is done of `data` against `schema`.
pub(crate) fn work_for(schema: &Value, data: &Value, limits: Limits) -> Work {
    match expansion(schema).saturating_mul(nodes(data)) {
        steps if steps <= limits.listed => Work::List,
        steps if steps <= limits.most => Work::First,
        _ => Work::Refuse,
    }
}

/// The values in a document, itself and every member and item below it.
pub(crate) fn nodes(document: &Value) -> u64 {
    let mut count = 0_u64;
    let mut pending = vec![document];
    while let Some(value) = pending.pop() {
        count += 1;
        match value {
            Value::Array(items) => pending.extend(items),
            Value::Object(members) => pending.extend(members.values()),
            _ => {}
        }
    }
    count
}

/// The schema's size with every `$ref` replaced by its target, counted where it
/// is used. A `$ref` back to a target that is being counted is one node: such a
/// schema is walked once for each level of the data, which the depth of the
/// data bounds.
pub(crate) fn expansion(schema: &Value) -> u64 {
    let mut walk = Walk {
        root: schema,
        known: HashMap::new(),
        open: HashSet::new(),
    };
    walk.count(schema, 0)
}

struct Walk<'a> {
    root: &'a Value,
    /// What each target is worth, once it is counted.
    known: HashMap<&'a str, u64>,
    /// The targets being counted now.
    open: HashSet<&'a str>,
}

/// The keywords that name another schema.
const REFERENCES: [&str; 3] = ["$ref", "$dynamicRef", "$recursiveRef"];

impl<'a> Walk<'a> {
    fn count(&mut self, value: &'a Value, depth: usize) -> u64 {
        if depth > MAX_EXPANSION_DEPTH {
            return u64::MAX;
        }
        let mut total = 1_u64;
        match value {
            Value::Array(items) => {
                for item in items {
                    total = total.saturating_add(self.count(item, depth + 1));
                }
            }
            Value::Object(members) => {
                for (name, member) in members {
                    total = total.saturating_add(self.count(member, depth + 1));
                    if let (true, Value::String(target)) =
                        (REFERENCES.contains(&name.as_str()), member)
                    {
                        total = total.saturating_add(self.target(target, depth + 1));
                    }
                }
            }
            _ => {}
        }
        total
    }

    /// What the target of a `$ref` adds where it is used. Only a reference into
    /// this document is followed: one that goes elsewhere is refused by the
    /// engine, which never fetches it.
    fn target(&mut self, reference: &'a str, depth: usize) -> u64 {
        let Some(pointer) = reference.strip_prefix('#') else {
            return 0;
        };
        if let Some(known) = self.known.get(pointer) {
            return *known;
        }
        if !self.open.insert(pointer) {
            return 0;
        }
        let found = if pointer.is_empty() {
            Some(self.root)
        } else {
            self.root.pointer(pointer)
        };
        let cost = found.map_or(0, |node| self.count(node, depth));
        self.open.remove(pointer);
        self.known.insert(pointer, cost);
        cost
    }
}
