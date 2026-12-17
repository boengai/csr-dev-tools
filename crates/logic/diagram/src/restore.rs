//! A stored diagram and a stored index, read item by item (ADR-0032 decision
//! 4; `src/diagram/codecs/restore.ts`). Nothing here fails: what is damaged
//! takes its default, and the rest is kept.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde_json::{Map, Value};

use crate::fields::{column_of, extra_of, text};
use crate::schema::{
    DiagramIndexEntry, DiagramSchema, Position, RelationKind, SchemaRelationship, SchemaTable,
};

/// What a stored time defaults to: `new Date(0).toISOString()`.
pub(crate) const EPOCH: &str = "1970-01-01T00:00:00.000Z";

const ENTRY_KEYS: [&str; 5] = ["createdAt", "id", "name", "tableCount", "updatedAt"];

/// A whole number that fits, as a count: text, a fraction or a negative number
/// is not one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "whole and in range"
)]
fn count(value: &Value) -> Option<u32> {
    if let Some(whole) = value.as_u64() {
        return u32::try_from(whole).ok();
    }
    let float = value.as_f64()?;
    (float.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&float)).then_some(float as u32)
}

fn entry_of(object: &Map<String, Value>, id: String) -> DiagramIndexEntry {
    DiagramIndexEntry {
        created_at: text(object, "createdAt", EPOCH),
        id,
        name: text(object, "name", "Untitled Diagram"),
        table_count: object.get("tableCount").and_then(count).unwrap_or(0),
        updated_at: text(object, "updatedAt", EPOCH),
        extra: extra_of(object, &ENTRY_KEYS),
    }
}

/// The keys of `diagrams` in the order `Object.keys` lists them: the whole
/// numbers first, from the least, then the rest as stored.
fn keys_in_javascript_order(diagrams: &Map<String, Value>) -> Vec<&String> {
    let index = |key: &String| {
        let digits = key.bytes().all(|byte| byte.is_ascii_digit());
        let canonical = key == "0" || !key.starts_with('0');
        key.parse::<u32>()
            .ok()
            .filter(|&n| digits && canonical && n < u32::MAX)
    };
    let (mut numbers, others): (Vec<_>, Vec<_>) =
        diagrams.keys().partition(|key| index(key).is_some());
    numbers.sort_by_key(|key| index(key));
    numbers.extend(others);
    numbers
}

/// `restoreIndex`: the stored entries that are objects with an id, each laid
/// over an entry with the default name and the epoch for its times, then
/// those of `diagrams` that are objects and have no entry, listed again so
/// they can still be opened.
pub fn restore_index(
    stored: Option<&Value>,
    diagrams: &Map<String, Value>,
) -> Vec<DiagramIndexEntry> {
    let listed = stored
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut index: Vec<DiagramIndexEntry> = listed
        .iter()
        .filter_map(Value::as_object)
        .map(|object| entry_of(object, text(object, "id", "")))
        .filter(|entry| !entry.id.is_empty())
        .collect();
    let known: BTreeSet<String> = index.iter().map(|entry| entry.id.clone()).collect();
    let lost = keys_in_javascript_order(diagrams)
        .into_iter()
        .filter(|id| !known.contains(*id) && diagrams.get(*id).is_some_and(Value::is_object));
    index.extend(lost.map(|id| entry_of(&Map::new(), id.clone())));
    index
}

/// The items of a stored list that are objects, each with the id it was stored
/// with, or an unused one: an item with none, or with one an earlier item has,
/// is kept under `t_0`, `t_1`, ... made from its place. The first of several
/// with one id keeps it, whatever names it keeps pointing at it. The id made
/// is none that any item of the list holds, nor one of `named`, the ids
/// something else in the diagram points at: a relationship to a table or
/// column that is gone would otherwise point at the one made.
fn restore_list<T>(
    stored: Option<&Value>,
    prefix: &str,
    named: &HashSet<&str>,
    mut read: impl FnMut(&Map<String, Value>, String) -> T,
) -> Vec<T> {
    let items = objects_of(stored);
    let mut taken: HashSet<String> = items
        .iter()
        .filter_map(|item| item.get("id")?.as_str().map(str::to_owned))
        .collect();
    let mut used: HashSet<String> = HashSet::new();
    let mut restored = Vec::with_capacity(items.len());
    for (place, item) in items.iter().enumerate() {
        let stored_id = item
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !used.contains(*id));
        let id = stored_id.map_or_else(
            || {
                let mut made = format!("{prefix}_{place}");
                while taken.contains(&made) || named.contains(made.as_str()) {
                    made.push('_');
                }
                taken.insert(made.clone());
                made
            },
            str::to_owned,
        );
        used.insert(id.clone());
        restored.push(read(item, id));
    }
    restored
}

fn objects_of(stored: Option<&Value>) -> Vec<&Map<String, Value>> {
    stored
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |list| {
            list.iter().filter_map(Value::as_object).collect()
        })
}

/// A coordinate that is a number, or 0.
fn coordinate(position: Option<&Map<String, Value>>, key: &str) -> f64 {
    position
        .and_then(|position| position.get(key))
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
}

fn table_of(object: &Map<String, Value>, id: String, named_columns: &HashSet<&str>) -> SchemaTable {
    let position = object.get("position").and_then(Value::as_object);
    SchemaTable {
        id,
        name: text(object, "name", "table"),
        columns: restore_list(object.get("columns"), "c", named_columns, column_of),
        position: Position {
            x: coordinate(position, "x"),
            y: coordinate(position, "y"),
        },
        extra: extra_of(object, &["columns", "id", "name", "position"]),
    }
}

fn relationship_of(object: &Map<String, Value>, id: String) -> SchemaRelationship {
    SchemaRelationship {
        id,
        relation_type: RelationKind::from_text(&text(object, "relationType", "1:N")),
        source_column_id: text(object, "sourceColumnId", ""),
        source_table_id: text(object, "sourceTableId", ""),
        target_column_id: text(object, "targetColumnId", ""),
        target_table_id: text(object, "targetTableId", ""),
        extra: extra_of(object, &RELATIONSHIP_KEYS),
    }
}

const RELATIONSHIP_KEYS: [&str; 6] = [
    "id",
    "relationType",
    "sourceColumnId",
    "sourceTableId",
    "targetColumnId",
    "targetTableId",
];

/// `restoreSchema`: the tables, their columns and the relationships of a stored
/// diagram that are objects. A relationship to a table that is gone is dropped,
/// and one to a column that is gone is kept. Of several tables stored with one
/// id, a relationship's end is the first that has its column.
pub fn restore_schema(stored: &Map<String, Value>) -> DiagramSchema {
    let links = objects_of(stored.get("relationships"));
    let named = |keys: [&str; 2]| -> HashSet<&str> {
        links
            .iter()
            .flat_map(|link| keys.iter().filter_map(|key| link.get(*key)?.as_str()))
            .collect()
    };
    let named_tables = named(["sourceTableId", "targetTableId"]);
    let named_columns = named(["sourceColumnId", "targetColumnId"]);
    let tables = restore_list(stored.get("tables"), "t", &named_tables, |object, id| {
        table_of(object, id, &named_columns)
    });
    let mut owner_of: HashMap<(String, String), String> = HashMap::new();
    for (stored_table, table) in objects_of(stored.get("tables")).iter().zip(&tables) {
        let Some(stored_id) = stored_table.get("id").and_then(Value::as_str) else {
            continue;
        };
        for column in &table.columns {
            owner_of
                .entry((stored_id.to_owned(), column.id.clone()))
                .or_insert_with(|| table.id.clone());
        }
    }
    let table_ids: BTreeSet<&str> = tables.iter().map(|table| table.id.as_str()).collect();
    let end = |table: String, column: &str| -> String {
        let key = (table, column.to_owned());
        owner_of.get(&key).cloned().unwrap_or(key.0)
    };
    let relationships = restore_list(
        stored.get("relationships"),
        "r",
        &HashSet::new(),
        relationship_of,
    )
    .into_iter()
    .map(|link| SchemaRelationship {
        source_table_id: end(link.source_table_id, &link.source_column_id),
        target_table_id: end(link.target_table_id, &link.target_column_id),
        ..link
    })
    .filter(|r| {
        table_ids.contains(r.source_table_id.as_str())
            && table_ids.contains(r.target_table_id.as_str())
    })
    .collect();
    DiagramSchema {
        tables,
        relationships,
    }
}
