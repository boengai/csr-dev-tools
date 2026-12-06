//! `validateDiagramSchema`, against `main`.

use logic_diagram::validate_diagram_schema;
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
