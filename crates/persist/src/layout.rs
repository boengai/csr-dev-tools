//! The dashboard layout, `feature_layout`: which Tool each slot opens, as
//! React's `usePersistFeatureLayout` stores it.

use serde_json::{Map, Value};

use crate::envelope::Envelope;
use crate::json;
use crate::number::as_js_number;
use crate::store::{Store, WriteFailed};

const VERSION: u32 = 2;

/// What a layout needs to know about the Tools. `persist` has no registry, so
/// the caller passes the registry's.
#[derive(Clone, Copy, Debug)]
pub struct LayoutTools<'a> {
    /// Every Tool key this build knows.
    pub known: &'a [&'a str],
    /// Keys a stored layout may hold from before a Tool was renamed, each with
    /// its current key.
    pub renamed: &'a [(&'a str, &'a str)],
    /// The layout nothing has changed: slot 0's Tool first.
    pub defaults: &'a [&'a str],
}

impl LayoutTools<'_> {
    fn knows(&self, tool: &str) -> bool {
        self.known.contains(&tool)
    }

    fn current<'a>(&'a self, stored: &'a str) -> &'a str {
        let renamed = self.renamed.iter().find(|(old, _)| *old == stored);
        renamed.map_or(stored, |(_, current)| current)
    }
}

/// The saved layout. It is a map, as React's is: a stored one may name slots
/// no dashboard shows, `"NaN"` among them, and one Tool twice. All of it is
/// written back.
#[derive(Debug)]
pub struct Layout {
    key: String,
    /// In the order JavaScript lists an object's keys.
    slots: Map<String, Value>,
}

impl Layout {
    /// The layout under `key`, as the app loads it when it starts. One saved
    /// at another version is written back as the current one, and one at
    /// version 1 or older is migrated first.
    pub fn load(store: &dyn Store, key: &str, tools: &LayoutTools) -> Self {
        let mut layout = Self {
            key: key.to_owned(),
            slots: Map::new(),
        };
        for (position, tool) in (0u32..).zip(tools.defaults) {
            layout.set_slot(position, Some(tool));
        }
        let envelope = Envelope::of(json::read(store, key));
        let rewrite = envelope.is_other_than(VERSION);
        let migrate = rewrite && envelope.version.is_some_and(|version| version <= 1.0);
        // React's migration reads `state.value`, which throws on a missing or
        // null state: the store keeps its default, and nothing is written.
        if migrate && envelope.state.as_ref().is_none_or(Value::is_null) {
            return layout;
        }
        let value = envelope.state.as_ref().and_then(|state| state.get("value"));
        let slots = value
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let slots = if migrate {
            migrated(slots, tools)
        } else {
            slots
        };
        layout.lay(slots, tools);
        if rewrite {
            // A failed write is swallowed (ADR-0032 decision 7).
            layout.save(store).ok();
        }
        layout
    }

    /// Lays stored slots over the default. A slot that is neither closed nor a
    /// Tool this build knows keeps its default, where it has one.
    fn lay(&mut self, slots: Map<String, Value>, tools: &LayoutTools) {
        for (position, tool) in slots {
            let readable = tool
                .as_str()
                .map_or(tool.is_null(), |tool| tools.knows(tool));
            if readable {
                self.slots.insert(position, tool);
            }
        }
        in_javascript_order(&mut self.slots);
    }

    /// The Tool in a slot. `None` for a slot that is closed or not there.
    pub fn slot(&self, position: u32) -> Option<&str> {
        self.slots
            .get(&position.to_string())
            .and_then(Value::as_str)
    }

    /// Puts a Tool in a slot, or closes it with `None`.
    pub fn set_slot(&mut self, position: u32, tool: Option<&str>) {
        let tool = tool.map_or(Value::Null, Value::from);
        self.slots.insert(position.to_string(), tool);
        in_javascript_order(&mut self.slots);
    }

    pub fn save(&self, store: &dyn Store) -> Result<(), WriteFailed> {
        let mut state = Map::new();
        state.insert("value".to_owned(), Value::Object(self.slots.clone()));
        let envelope = Envelope::wrap(Value::Object(state), VERSION);
        json::write(store, &self.key, &envelope)
    }
}

/// `migrateLayoutValue` (`src/utils/dashboard.ts`): each renamed key becomes
/// the current one, and what is then no known Tool closes its slot. Each
/// position becomes `Number(key)`.
fn migrated(mut slots: Map<String, Value>, tools: &LayoutTools) -> Map<String, Value> {
    // Of two keys for one position, the later one here wins, as in React.
    in_javascript_order(&mut slots);
    let slots = slots.into_iter().map(|(position, stored)| {
        let current = stored.as_str().map(|stored| tools.current(stored));
        let tool = current.filter(|tool| tools.knows(tool));
        (
            as_js_number(&position),
            tool.map_or(Value::Null, Value::from),
        )
    });
    slots.collect()
}

/// JavaScript lists an object's array indices first, by number, then every
/// other key in the order it was added.
fn in_javascript_order(slots: &mut Map<String, Value>) {
    let index = |key: &str| {
        let index = key.parse::<u32>().ok();
        // Only as JavaScript writes the number: `01` is an ordinary key.
        let index = index.filter(|index| index.to_string() == key);
        index.unwrap_or(u32::MAX)
    };
    let mut entries: Vec<_> = std::mem::take(slots).into_iter().collect();
    entries.sort_by_key(|(key, _)| index(key));
    slots.extend(entries);
}
