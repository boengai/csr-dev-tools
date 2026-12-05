//! How much checking a schema and some data ask for, worked out before any is
//! done. The engine collects errors by walking the schema once for every value
//! that reaches it, and a `$ref` walks its target again where it is used: a
//! definition that refers to the next one twice, forty times over, is a walk of
//! 2⁴⁰ steps for a value that conforms. Nothing in the engine can be stopped
//! once it runs, so a request past [`MAX_WORK`] is refused before it starts.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

use crate::scan::{depth, nodes};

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

/// What a `$ref` to one of the five bundled meta-schemas adds where it is used.
const META_SCHEMA_NODES: u64 = 1_000;

/// What is done of `data` against `schema`.
pub(crate) fn work_for(schema: &Value, data: &Value, limits: Limits) -> Work {
    let size = measure(schema);
    // A schema that reaches its own definition by `fan` paths from each level
    // is walked `fan` times as often for each level of the data it descends.
    let depth = u32::try_from(depth(data)).unwrap_or(u32::MAX);
    let steps = size
        .work
        .saturating_mul(nodes(data))
        .saturating_mul(size.fan.checked_pow(depth).unwrap_or(u64::MAX));
    match steps {
        steps if steps <= limits.listed => Work::List,
        steps if steps <= limits.most => Work::First,
        _ => Work::Refuse,
    }
}

/// The schema's size with every `$ref` replaced by its target, counted where it
/// is used, and how often a target is reached from itself.
pub(crate) struct Size {
    pub(crate) work: u64,
    /// The most paths back to one target from inside it: 1 for a schema that
    /// recurses once for each level of the data (a tree of any width), 2 or
    /// more for one that reaches its own definition twice, which the engine
    /// walks twice as often at each level.
    pub(crate) fan: u64,
}

/// The size of `schema` (see [`Size`]). A `$ref` back to a target that is being
/// counted is one node, and counted as a path back.
pub(crate) fn measure(schema: &Value) -> Size {
    let id = ["$id", "id"]
        .iter()
        .find_map(|name| match schema.get(name) {
            Some(Value::String(id)) => Some(id.trim_end_matches('#')),
            _ => None,
        });
    let mut walk = Walk {
        root: schema,
        id,
        names: names(schema),
        known: HashMap::new(),
        open: HashSet::new(),
        back: HashMap::new(),
        deepest: 0,
    };
    let work = walk.count(schema, 0);
    Size {
        work,
        fan: walk.back.values().copied().max().unwrap_or(1).max(1),
    }
}

/// The subschemas that have a name of their own: by the `$id` (or `id`) of one
/// inside the schema, and `#name` by an `$anchor`. The engine resolves a `$ref`
/// to either, so a count that did not follow them would not know what a
/// request costs.
fn names(schema: &Value) -> BTreeMap<String, &Value> {
    let mut found = BTreeMap::new();
    let mut pending = vec![(schema, true)];
    while let Some((value, is_root)) = pending.pop() {
        match value {
            Value::Array(items) => pending.extend(items.iter().map(|item| (item, false))),
            Value::Object(members) => {
                if !is_root {
                    for key in ["$id", "id"] {
                        if let Some(Value::String(id)) = members.get(key) {
                            found
                                .entry(id.trim_end_matches('#').to_owned())
                                .or_insert(value);
                        }
                    }
                }
                for key in ["$anchor", "$dynamicAnchor"] {
                    if let Some(Value::String(name)) = members.get(key) {
                        found.entry(format!("#{name}")).or_insert(value);
                    }
                }
                pending.extend(members.values().map(|item| (item, false)));
            }
            _ => {}
        }
    }
    found
}

struct Walk<'a> {
    root: &'a Value,
    /// The schema's own `$id`, which a `$ref` may start with.
    id: Option<&'a str>,
    names: BTreeMap<String, &'a Value>,
    /// What each target is worth once it is counted, and how deep it goes.
    known: HashMap<&'a str, (u64, usize)>,
    /// The targets being counted now.
    open: HashSet<&'a str>,
    /// How many times each target was reached from inside itself.
    back: HashMap<&'a str, u64>,
    /// The deepest level reached so far, to give a target its height.
    deepest: usize,
}

/// The keywords that name another schema.
const REFERENCES: [&str; 3] = ["$ref", "$dynamicRef", "$recursiveRef"];

impl<'a> Walk<'a> {
    fn count(&mut self, value: &'a Value, depth: usize) -> u64 {
        self.deepest = self.deepest.max(depth);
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
    /// this document, or to a meta-schema the build bundles, is followed: one
    /// that goes elsewhere is refused by the engine, which never fetches it.
    fn target(&mut self, reference: &'a str, depth: usize) -> u64 {
        if let Some(&(cost, height)) = self.known.get(reference) {
            self.deepest = self.deepest.max(depth + height);
            return if depth + height > MAX_EXPANSION_DEPTH {
                u64::MAX
            } else {
                cost
            };
        }
        let Some(node) = self.resolve(reference) else {
            return if is_meta_schema(reference) {
                META_SCHEMA_NODES
            } else {
                0
            };
        };
        if !self.open.insert(reference) {
            *self.back.entry(reference).or_insert(0) += 1;
            return 0;
        }
        let outer = std::mem::replace(&mut self.deepest, depth);
        let cost = self.count(node, depth);
        let height = self.deepest - depth;
        self.deepest = self.deepest.max(outer);
        self.open.remove(reference);
        self.known.insert(reference, (cost, height));
        cost
    }

    /// The subschema a reference names, in this document: a JSON Pointer after
    /// `#`, an anchor, or an `$id` that is the schema's own or a subschema's.
    fn resolve(&self, reference: &str) -> Option<&'a Value> {
        let (base, fragment) = reference.split_once('#').unwrap_or((reference, ""));
        let document = if base.is_empty() || self.id.is_some_and(|id| names_it(id, base)) {
            self.root
        } else {
            self.by_id(base)?
        };
        match fragment {
            "" => Some(document),
            pointer if pointer.starts_with('/') => document.pointer(pointer),
            anchor => self.names.get(&format!("#{anchor}")).copied(),
        }
    }

    /// The subschema whose `$id` is `base`, or ends with it after a `/`.
    fn by_id(&self, base: &str) -> Option<&'a Value> {
        self.names.get(base).copied().or_else(|| {
            self.names
                .iter()
                .find(|(id, _)| names_it(id, base))
                .map(|(_, node)| *node)
        })
    }
}

/// Whether `id` is `base`, or ends with it after a `/` (a relative reference).
fn names_it(id: &str, base: &str) -> bool {
    id == base
        || id
            .strip_suffix(base)
            .is_some_and(|before| before.ends_with('/'))
}

/// A reference to one of the meta-schemas the build bundles.
fn is_meta_schema(reference: &str) -> bool {
    ["http://json-schema.org/", "https://json-schema.org/"]
        .iter()
        .any(|prefix| reference.starts_with(prefix))
}

/// The schema's size, as the tests count it.
#[cfg(test)]
pub(crate) fn expansion(schema: &Value) -> u64 {
    measure(schema).work
}
