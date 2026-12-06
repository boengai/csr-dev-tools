//! Where this crate answers differently from `main` on purpose. Each test
//! says what `main` does, and checks what this crate does.

use logic_diagram::{
    DiagramStorage, MemoryTextStore, STORAGE_KEY, StoredDiagrams, validate_diagram_schema,
};
use serde_json::json;

fn stored(text: &str) -> StoredDiagrams<MemoryTextStore> {
    StoredDiagrams::new(MemoryTextStore::with(&[(STORAGE_KEY, text)]), String::new)
}

/// `main` keeps a table count that is not a whole number that fits 32 bits
/// (`1.5`, `-2`, `"3"`); a count is a `u32` here, so it reads as 0.
#[test]
fn a_table_count_that_is_no_u32_reads_as_zero() {
    let text = r#"{"diagrams":{},"index":[{"id":"a","name":"A","tableCount":1.5},{"id":"b","name":"B","tableCount":-2},{"id":"c","name":"C","tableCount":"3"},{"id":"d","name":"D","tableCount":4294967296},{"id":"e","name":"E","tableCount":7}]}"#;
    let counts: Vec<u32> = stored(text)
        .load_index()
        .iter()
        .map(|entry| entry.table_count)
        .collect();
    assert_eq!(counts, [0, 0, 0, 0, 7]);
}

/// `main` keeps half an emoji (a lone surrogate) in a name; Rust text cannot
/// hold it, so it is read as U+FFFD (ADR-0032 decision 4).
#[test]
fn half_an_emoji_in_a_name_is_read_as_the_replacement_character() {
    let text = r#"{"diagrams":{},"index":[{"id":"a","name":"half \ud83d emoji","tableCount":0}]}"#;
    assert_eq!(stored(text).load_index()[0].name, "half \u{fffd} emoji");
}

/// `main` hands back the constraints it was given, whatever they were; a
/// column here always has the four flags, a missing or damaged one false.
#[test]
fn a_column_always_has_the_four_constraint_flags() {
    let input = json!({
        "relationships": [],
        "tables": [{"id": "t", "name": "n", "position": {"x": 0, "y": 0}, "columns": [
            {"id": "c", "name": "c", "type": "INT", "constraints": {"isUnique": true}}
        ]}]
    });
    let schema = serde_json::to_value(validate_diagram_schema(&input).unwrap()).unwrap();
    assert_eq!(
        schema["tables"][0]["columns"][0]["constraints"],
        json!({"isForeignKey": false, "isNullable": false, "isPrimaryKey": false, "isUnique": true})
    );
}
