//! A stored diagram and a stored index, read item by item (ADR-0032 decision
//! 4; `src/diagram/codecs/restore.ts`). Nothing here fails: what is damaged
//! takes its default, and the rest is kept.

use std::collections::BTreeSet;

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
/// with, or one made from its place that no other item has: `t_0`, `t_1`, ...
fn restore_list<T>(
    stored: Option<&Value>,
    prefix: &str,
    mut read: impl FnMut(&Map<String, Value>, &str) -> T,
) -> Vec<T> {
    let items: Vec<&Map<String, Value>> = stored
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |list| {
            list.iter().filter_map(Value::as_object).collect()
        });
    let taken: BTreeSet<&str> = items
        .iter()
        .filter_map(|item| item.get("id")?.as_str())
        .collect();
    let mut restored = Vec::with_capacity(items.len());
    for (place, item) in items.iter().enumerate() {
        let mut fallback = format!("{prefix}_{place}");
        while taken.contains(fallback.as_str()) {
            fallback.push('_');
        }
        restored.push(read(item, &fallback));
    }
    restored
}

/// A coordinate that is a number, or 0.
fn coordinate(position: Option<&Map<String, Value>>, key: &str) -> f64 {
    position
        .and_then(|position| position.get(key))
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
}

fn table_of(object: &Map<String, Value>, fallback: &str) -> SchemaTable {
    let position = object.get("position").and_then(Value::as_object);
    SchemaTable {
        id: text(object, "id", fallback),
        name: text(object, "name", "table"),
        columns: restore_list(object.get("columns"), "c", column_of),
        position: Position {
            x: coordinate(position, "x"),
            y: coordinate(position, "y"),
        },
    }
}

fn relationship_of(object: &Map<String, Value>, fallback: &str) -> SchemaRelationship {
    SchemaRelationship {
        id: text(object, "id", fallback),
        relation_type: RelationKind::from_text(&text(object, "relationType", "1:N")),
        source_column_id: text(object, "sourceColumnId", ""),
        source_table_id: text(object, "sourceTableId", ""),
        target_column_id: text(object, "targetColumnId", ""),
        target_table_id: text(object, "targetTableId", ""),
    }
}

/// `restoreSchema`: the tables, their columns and the relationships of a stored
/// diagram that are objects. A relationship to a table that is gone is dropped,
/// and one to a column that is gone is kept.
pub fn restore_schema(stored: &Map<String, Value>) -> DiagramSchema {
    let tables = restore_list(stored.get("tables"), "t", table_of);
    let table_ids: BTreeSet<&str> = tables.iter().map(|table| table.id.as_str()).collect();
    let relationships = restore_list(stored.get("relationships"), "r", relationship_of)
        .into_iter()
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
