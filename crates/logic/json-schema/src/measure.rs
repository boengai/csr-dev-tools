//! The size of a schema with every `$ref` followed, and how often it reaches
//! itself. The engine walks the schema once for every value that reaches it,
//! and a `$ref` walks its target again where it is used.

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::scan::nodes;

/// How deep the expansion of a schema may go, `$ref` hops and nesting together,
/// before it is counted as too much.
const MAX_EXPANSION_DEPTH: usize = 1_000;

/// How many values the count visits before it gives up and says too much. A
/// target that reaches a target still being counted is counted again at each
/// use, so a schema may ask for more than its size.
const MAX_VISITS: u64 = 4_000_000;

/// What a `$ref` to one of the five bundled meta-schemas adds where it is used.
const META_SCHEMA_NODES: u64 = 1_000;

/// The keywords that name another schema.
const REFERENCES: [&str; 3] = ["$ref", "$dynamicRef", "$recursiveRef"];

/// The keywords whose members are names the user chose, not keywords.
const MAPS: [&str; 6] = [
    "properties",
    "patternProperties",
    "definitions",
    "$defs",
    "dependencies",
    "dependentSchemas",
];

/// The keywords whose value is data, not a schema.
const LITERALS: [&str; 5] = ["enum", "const", "default", "examples", "example"];

/// The keywords that check the same value again, not one below it.
const SAME_VALUE: [&str; 7] = ["allOf", "anyOf", "oneOf", "not", "if", "then", "else"];

/// The schema's size with every `$ref` replaced by its target, counted where it
/// is used, and how often it reaches itself.
pub(crate) struct Size {
    pub(crate) work: u64,
    /// The most paths back to one target from inside it that lead to the same
    /// value of the data: 1 for a schema that recurses once for each level (a
    /// list, or a tree whose `left` and `right` are different children), 2 or
    /// more for one that reaches the same child twice, which the engine walks
    /// twice as often at each level.
    pub(crate) fan: u64,
}

/// The size of `schema` (see [`Size`]).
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
        open: HashMap::new(),
        hits: HashMap::new(),
        trail: Vec::new(),
        opened: 0,
        lowest: usize::MAX,
        deepest: 0,
        visits: 0,
    };
    let work = walk.count(schema, 0);
    Size {
        work,
        fan: walk.hits.values().copied().max().unwrap_or(1).max(1),
    }
}

/// The schema's size, as the tests count it.
#[cfg(test)]
pub(crate) fn expansion(schema: &Value) -> u64 {
    measure(schema).work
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
    /// The targets being counted now: when each was opened, and how far down
    /// the schema (`trail`) it was.
    open: HashMap<&'a str, (usize, usize)>,
    /// How many times each target was reached from inside itself, by the keys
    /// below it that lead to a value of the data.
    hits: HashMap<(&'a str, Vec<String>), u64>,
    /// The keys and indexes from the root of the schema to where the count is.
    trail: Vec<String>,
    /// How many targets have been opened.
    opened: usize,
    /// The earliest-opened target that a back-edge reached since it was reset.
    lowest: usize,
    /// The deepest level reached so far, to give a target its height.
    deepest: usize,
    visits: u64,
}

impl<'a> Walk<'a> {
    fn count(&mut self, value: &'a Value, depth: usize) -> u64 {
        self.deepest = self.deepest.max(depth);
        self.visits += 1;
        if depth > MAX_EXPANSION_DEPTH || self.visits > MAX_VISITS {
            return u64::MAX;
        }
        let mut total = 1_u64;
        match value {
            Value::Array(items) => {
                let same = self
                    .trail
                    .last()
                    .is_some_and(|key| SAME_VALUE.contains(&key.as_str()));
                for (place, item) in items.iter().enumerate() {
                    self.trail.push(if same {
                        String::new()
                    } else {
                        place.to_string()
                    });
                    total = total.saturating_add(self.count(item, depth + 1));
                    self.trail.pop();
                }
            }
            Value::Object(members) => {
                let keywords = !self
                    .trail
                    .last()
                    .is_some_and(|key| MAPS.contains(&key.as_str()));
                for (name, member) in members {
                    if keywords && LITERALS.contains(&name.as_str()) {
                        total = total.saturating_add(nodes(member));
                        continue;
                    }
                    self.trail.push(name.clone());
                    total = total.saturating_add(self.count(member, depth + 1));
                    self.trail.pop();
                    if let (true, true, Value::String(target)) =
                        (keywords, REFERENCES.contains(&name.as_str()), member)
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
        if let Some(&(when, at)) = self.open.get(reference) {
            let leads_to = self.trail[at..]
                .iter()
                .filter(|key| !SAME_VALUE.contains(&key.as_str()) && !key.is_empty())
                .cloned()
                .collect();
            *self.hits.entry((reference, leads_to)).or_insert(0) += 1;
            self.lowest = self.lowest.min(when);
            return 0;
        }
        self.opened += 1;
        let mine = self.opened;
        self.open.insert(reference, (mine, self.trail.len()));
        let outer_lowest = std::mem::replace(&mut self.lowest, usize::MAX);
        let outer_deepest = std::mem::replace(&mut self.deepest, depth);
        let cost = self.count(node, depth);
        let height = self.deepest - depth;
        self.deepest = self.deepest.max(outer_deepest);
        self.open.remove(reference);
        // What reaches a target still being counted is counted again at each
        // use, so that each use adds its path back.
        if self.lowest >= mine {
            self.known.insert(reference, (cost, height));
        }
        self.lowest = self.lowest.min(outer_lowest);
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
