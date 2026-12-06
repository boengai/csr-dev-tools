//! Reading a stored value as the type `main`'s `restoreJson` lays it over:
//! a part of the wrong kind takes its default, and a field the type does not
//! name stays with the value it was stored with.

use serde_json::{Map, Value};

use crate::schema::{ColumnConstraint, ColumnType, Extra, TableColumn};

/// The text under `key`, or `default` where there is none or it is not text.
pub(crate) fn text(object: &Map<String, Value>, key: &str, default: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_owned()
}

/// The fields of `object` that are not among `known`, in their order.
pub(crate) fn extra_of(object: &Map<String, Value>, known: &[&str]) -> Extra {
    let others = object
        .iter()
        .filter(|(key, _)| !known.contains(&key.as_str()));
    others
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn flag(object: &Map<String, Value>, key: &str) -> bool {
    object.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// A column's constraints. A part that is not an object, or a flag that is not
/// a boolean, reads as not set.
pub(crate) fn constraint_of(stored: Option<&Value>) -> ColumnConstraint {
    let empty = Map::new();
    let object = stored.and_then(Value::as_object).unwrap_or(&empty);
    ColumnConstraint {
        is_foreign_key: flag(object, "isForeignKey"),
        is_nullable: flag(object, "isNullable"),
        is_primary_key: flag(object, "isPrimaryKey"),
        is_unique: flag(object, "isUnique"),
        extra: extra_of(
            object,
            &["isForeignKey", "isNullable", "isPrimaryKey", "isUnique"],
        ),
    }
}

/// A column from a stored object, `fallback` standing in for an id it lacks.
pub(crate) fn column_of(object: &Map<String, Value>, fallback: &str) -> TableColumn {
    TableColumn {
        constraints: constraint_of(object.get("constraints")),
        id: text(object, "id", fallback),
        name: text(object, "name", "column"),
        column_type: ColumnType::from_text(&text(object, "type", "VARCHAR")),
        extra: extra_of(object, &["constraints", "id", "name", "type"]),
    }
}
