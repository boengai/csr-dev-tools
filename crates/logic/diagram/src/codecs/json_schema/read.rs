//! The two passes over the definitions.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::JsonSchemaError;
use super::entries::{entries, key_text, property, truthy};
use crate::codecs::ParseResult;
use crate::document::DbmlError;
use crate::geometry::js_number;
use crate::layout::grid_positions;
use crate::minters::IdMinters;
use crate::schema::{
    ColumnConstraint, ColumnType, Extra, RelationKind, SchemaRelationship, SchemaTable, TableColumn,
};

/// `mapJsonType`: `INT` for a property with a `$ref`, else by its `type`, and
/// `TEXT` for any other. A `type` is looked up by its text, so `["string"]` is
/// `string`. (`main` looks it up in a plain object, which finds the properties
/// of `Object.prototype` too: `constructor` is a function and a column type
/// that is not text. Here it is `TEXT`; DIFFERENCES.)
fn map_json_type(prop: &Value) -> Result<ColumnType, JsonSchemaError> {
    if property(prop, "$ref").is_some_and(truthy) {
        return Ok(ColumnType::Int);
    }
    let Some(kind) = property(prop, "type").filter(|kind| truthy(kind)) else {
        return Ok(ColumnType::Text);
    };
    let key = key_text(kind).map_err(JsonSchemaError::new)?;
    Ok(match key.as_str() {
        "array" | "object" => ColumnType::Json,
        "boolean" => ColumnType::Boolean,
        "integer" => ColumnType::Int,
        "number" => ColumnType::Float,
        "string" => ColumnType::Varchar,
        _ => ColumnType::Text,
    })
}

/// `new Set(def.required ?? [])`: the names, where it is a list of them, or the
/// letters of a text, which a set takes it to be. A number, a flag or an object
/// is not iterable, and throws.
fn required_names(def: &Value) -> Result<HashSet<String>, JsonSchemaError> {
    let what = match property(def, "required") {
        None | Some(Value::Null) => return Ok(HashSet::new()),
        Some(Value::Array(items)) => {
            return Ok(items
                .iter()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect());
        }
        Some(Value::String(text)) => {
            return Ok(text.chars().map(String::from).collect());
        }
        Some(Value::Number(number)) => {
            format!("number {}", js_number(number.as_f64().unwrap_or(0.0)))
        }
        Some(Value::Bool(flag)) => format!("boolean {flag}"),
        Some(Value::Object(_)) => "object".to_owned(),
    };
    Err(JsonSchemaError::new(format!(
        "{what} is not iterable (cannot read property Symbol(Symbol.iterator))"
    )))
}

/// The definitions of a schema: `definitions`, or `$defs` where that is `null`
/// or missing, and none unless it is an object or an array. A schema that is
/// `null` throws; one that is any other value has none.
fn definitions(schema: &Value) -> Result<Option<&Value>, JsonSchemaError> {
    if schema.is_null() {
        let message = "Cannot read properties of null (reading 'definitions')";
        return Err(JsonSchemaError::new(message));
    }
    let found = property(schema, "definitions")
        .filter(|value| !value.is_null())
        .or_else(|| property(schema, "$defs"));
    Ok(found.filter(|value| matches!(value, Value::Object(_) | Value::Array(_))))
}

/// A column for each property of the definition that is an object.
fn columns(def: &Value, minters: &mut dyn IdMinters) -> Result<Vec<TableColumn>, JsonSchemaError> {
    let required = required_names(def)?;
    let props = property(def, "properties").map_or_default(entries);
    let mut columns = Vec::new();
    for (name, prop) in props {
        if !matches!(prop, Value::Object(_) | Value::Array(_)) {
            continue;
        }
        let is_primary_key = name == "id";
        let constraints = ColumnConstraint {
            is_foreign_key: property(prop, "$ref").is_some_and(truthy),
            is_nullable: !required.contains(&name) && !is_primary_key,
            is_primary_key,
            is_unique: is_primary_key,
            extra: Extra::new(),
        };
        columns.push(TableColumn {
            constraints,
            id: minters.column(),
            name,
            column_type: map_json_type(prop)?,
            extra: Extra::new(),
        });
    }
    Ok(columns)
}

/// `resolveRefName`: the name after `#/definitions/` or `#/$defs/`, where that
/// is in the text and has something after it on its line.
fn ref_name(text: &str) -> Option<&str> {
    text.match_indices('#').find_map(|(at, _)| {
        let rest = text.get(at..)?;
        let name = rest
            .strip_prefix("#/definitions/")
            .or_else(|| rest.strip_prefix("#/$defs/"))?;
        let end = name
            .find(['\n', '\r', '\u{2028}', '\u{2029}'])
            .unwrap_or(name.len());
        name.get(..end).filter(|name| !name.is_empty())
    })
}

/// A table with its columns by name (of two with one name the first) and its
/// first key, so that a `$ref` finds them without a scan.
struct Looked<'a> {
    by_name: HashMap<&'a str, &'a TableColumn>,
    key: Option<&'a TableColumn>,
    table: &'a SchemaTable,
}

impl<'a> Looked<'a> {
    fn new(table: &'a SchemaTable) -> Self {
        let mut by_name = HashMap::new();
        for column in &table.columns {
            by_name.entry(column.name.as_str()).or_insert(column);
        }
        let key = table.columns.iter().find(|c| c.constraints.is_primary_key);
        Self {
            by_name,
            key,
            table,
        }
    }
}

/// The relations of the properties with a `$ref` to a definition that is a table:
/// a 1:N from the key of that table (its first column where it has none) to the
/// property's column.
fn references(
    defs: &[(String, &Value)],
    tables: &[SchemaTable],
    minters: &mut dyn IdMinters,
) -> Result<Vec<SchemaRelationship>, JsonSchemaError> {
    let by_name: HashMap<&str, Looked> = tables
        .iter()
        .map(|t| (t.name.as_str(), Looked::new(t)))
        .collect();
    let mut relationships = Vec::new();
    for (name, def) in defs {
        let Some(source) = by_name.get(name.as_str()) else {
            continue;
        };
        let props = property(def, "properties").map_or_default(entries);
        for (prop_name, prop) in props {
            let Some(reference) = property(prop, "$ref").filter(|r| truthy(r)) else {
                continue;
            };
            let Some(text) = reference.as_str() else {
                return Err(JsonSchemaError::new("ref.match is not a function"));
            };
            let Some(target) = ref_name(text).and_then(|n| by_name.get(n)) else {
                continue;
            };
            let source_column = source.by_name.get(prop_name.as_str());
            let target_column = target.key.or_else(|| target.table.columns.first());
            let (Some(source_column), Some(target_column)) = (source_column, target_column) else {
                continue;
            };
            relationships.push(SchemaRelationship {
                id: minters.relation(),
                relation_type: RelationKind::OneToMany,
                source_column_id: target_column.id.clone(),
                source_table_id: target.table.id.clone(),
                target_column_id: source_column.id.clone(),
                target_table_id: source.table.id.clone(),
                extra: Extra::new(),
            });
        }
    }
    Ok(relationships)
}

pub(super) fn parse(
    schema: &Value,
    minters: &mut dyn IdMinters,
) -> Result<ParseResult, JsonSchemaError> {
    let Some(definitions) = definitions(schema)? else {
        return Ok(ParseResult::default());
    };
    let defs = entries(definitions);
    let mut errors = Vec::new();
    let mut tables = Vec::new();
    for (name, def) in &defs {
        if !matches!(def, Value::Object(_) | Value::Array(_)) {
            let message = format!("Skipped definition \"{name}\": not a valid object");
            errors.push(DbmlError { line: 0, message });
            continue;
        }
        let columns = columns(def, minters)?;
        tables.push(SchemaTable {
            columns,
            id: minters.table(),
            name: name.clone(),
            position: crate::schema::Position::default(),
            extra: Extra::new(),
        });
    }
    let positions = grid_positions(tables.len());
    for (table, position) in tables.iter_mut().zip(positions) {
        table.position = position;
    }
    let relationships = references(&defs, &tables, minters)?;
    Ok(ParseResult {
        errors,
        relationships,
        tables,
    })
}
