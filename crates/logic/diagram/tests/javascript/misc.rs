//! `validateDiagramSchema`, the column handle ids and the grid.

use logic_diagram::{
    HandleKind, column_handle_id, grid_positions, parse_column_handle_id, validate_diagram_schema,
};
use serde::Deserialize;
use serde_json::Value;

use crate::corpus;

#[derive(Deserialize)]
pub(crate) struct Validation {
    /// Absent when main was given `undefined`.
    #[serde(default)]
    input: Value,
    schema: Option<Value>,
    valid: bool,
}

#[derive(Deserialize)]
pub(crate) struct Handle {
    #[serde(rename = "columnId")]
    column_id: String,
    #[serde(rename = "handle")]
    id: String,
    kind: String,
    table: String,
}

#[derive(Deserialize)]
pub(crate) struct Read {
    column: Option<String>,
    handle: String,
    kind: String,
    table: String,
}

fn kind(text: &str) -> HandleKind {
    if text == "source" {
        HandleKind::Source
    } else {
        HandleKind::Target
    }
}

/// A column's constraints as this crate keeps them: an object of the four
/// flags, where `main` keeps what was stored.
fn with_flags(mut schema: Value) -> Value {
    for table in schema["tables"].as_array_mut().into_iter().flatten() {
        for column in table["columns"].as_array_mut().into_iter().flatten() {
            let old = column["constraints"].take();
            let mut object = old.as_object().cloned().unwrap_or_default();
            for flag in ["isForeignKey", "isNullable", "isPrimaryKey", "isUnique"] {
                if !object.get(flag).is_some_and(Value::is_boolean) {
                    object.insert(flag.to_owned(), Value::Bool(false));
                }
            }
            column["constraints"] = Value::Object(object);
        }
    }
    schema
}

/// `main`'s key order is not kept: positions that are whole are numbers.
#[test]
fn a_schema_is_valid_when_main_says_so_and_is_read_as_main_reads_it() {
    let rows = corpus().validate;
    assert!(rows.len() > 400 && rows.iter().filter(|row| row.valid).count() > 50);
    for row in rows {
        let read = validate_diagram_schema(&row.input);
        assert_eq!(read.is_some(), row.valid, "{}", row.input);
        if let (Some(read), Some(main)) = (read, row.schema) {
            assert_eq!(
                serde_json::to_value(read).unwrap(),
                with_flags(main),
                "{}",
                row.input
            );
        }
    }
}

#[test]
fn a_handle_id_is_made_and_read_as_main_makes_and_reads_it() {
    let corpus = corpus();
    assert!(corpus.handles.len() > 250 && corpus.reads.len() > 2000);
    for row in corpus.handles {
        assert_eq!(
            column_handle_id(&row.table, &row.column_id, kind(&row.kind)),
            row.id
        );
    }
    for row in corpus.reads {
        assert_eq!(
            parse_column_handle_id(&row.handle, &row.table, kind(&row.kind)),
            row.column,
            "{row:?}",
            row = (&row.handle, &row.table, &row.kind)
        );
    }
}

#[test]
fn the_grid_is_main_s_for_each_count() {
    for (count, main) in corpus().grid.iter().enumerate() {
        let ours: Vec<(f64, f64)> = grid_positions(count).iter().map(|p| (p.x, p.y)).collect();
        let main: Vec<(f64, f64)> = main
            .iter()
            .map(|p| (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap()))
            .collect();
        assert_eq!(ours, main, "{count} tables");
    }
}
