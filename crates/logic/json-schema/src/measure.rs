//! The size of a schema with every `$ref` followed, and how often it reaches
//! itself. The engine walks the schema once for every value that reaches it,
//! and a `$ref` walks its target again where it is used.

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::resolve::{is_meta_schema, names, names_it, percent_decoded};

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

/// The keywords whose value is data, or a place for definitions: neither is
/// checked where it stands.
const UNCHECKED: [&str; 7] = [
    "enum",
    "const",
    "default",
    "examples",
    "example",
    "definitions",
    "$defs",
];

/// The keywords that may select a child that another keyword selects too.
const OVERLAPS: [&str; 6] = [
    "patternProperties",
    "additionalProperties",
    "additionalItems",
    "contains",
    "unevaluatedProperties",
    "unevaluatedItems",
];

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
    measure_within(schema, MAX_VISITS)
}

/// [`measure`] giving up after `visits` values, so that a test can reach it.
fn measure_within(schema: &Value, visits: u64) -> Size {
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
        most: visits,
    };
    let work = walk.count(schema, 0, false);
    // A hit by a key that may overlap counts with the others of its target.
    let wild = vec!["*".to_owned()];
    let mut fan = 1;
    for ((target, leads_to), hits) in &walk.hits {
        let overlapping = if *leads_to == wild {
            0
        } else {
            walk.hits
                .get(&(*target, wild.clone()))
                .copied()
                .unwrap_or(0)
        };
        fan = fan.max(hits + overlapping);
    }
    Size { work, fan }
}

/// The schema's size, as the tests count it.
#[cfg(test)]
pub(crate) fn expansion(schema: &Value) -> u64 {
    measure(schema).work
}

/// [`expansion`] giving up after `visits` values.
#[cfg(test)]
pub(crate) fn expansion_within(schema: &Value, visits: u64) -> u64 {
    measure_within(schema, visits).work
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
    most: u64,
}

impl<'a> Walk<'a> {
    fn count(&mut self, value: &'a Value, depth: usize, is_map: bool) -> u64 {
        self.deepest = self.deepest.max(depth);
        self.visits += 1;
        if depth > MAX_EXPANSION_DEPTH || self.visits > self.most {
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
                    total = total.saturating_add(self.count(item, depth + 1, false));
                    self.trail.pop();
                }
            }
            Value::Object(members) => {
                let keywords = !is_map;
                for (name, member) in members {
                    // Data is not checked, and a definition is checked only
                    // where a `$ref` uses it, which is counted there.
                    if keywords && UNCHECKED.contains(&name.as_str()) {
                        total = total.saturating_add(1);
                        continue;
                    }
                    let of_names = keywords && MAPS.contains(&name.as_str());
                    self.trail.push(name.clone());
                    total = total.saturating_add(self.count(member, depth + 1, of_names));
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
            let mut leads_to: Vec<String> = self.trail[at..]
                .iter()
                .filter(|key| !SAME_VALUE.contains(&key.as_str()) && !key.is_empty())
                .cloned()
                .collect();
            // These select children that `properties` or `items` select too,
            // so they count with every one of them.
            if leads_to.iter().any(|key| OVERLAPS.contains(&key.as_str())) {
                leads_to = vec!["*".to_owned()];
            }
            *self.hits.entry((reference, leads_to)).or_insert(0) += 1;
            self.lowest = self.lowest.min(when);
            return 0;
        }
        self.opened += 1;
        let mine = self.opened;
        self.open.insert(reference, (mine, self.trail.len()));
        let outer_lowest = std::mem::replace(&mut self.lowest, usize::MAX);
        let outer_deepest = std::mem::replace(&mut self.deepest, depth);
        let cost = self.count(node, depth, false);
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
            pointer if pointer.starts_with('/') => document
                .pointer(pointer)
                .or_else(|| document.pointer(&percent_decoded(pointer))),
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
