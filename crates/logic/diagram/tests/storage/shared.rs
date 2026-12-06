//! What a shared or counted store does, and a store nested too deep to read.

use std::rc::Rc;

use logic_diagram::{DiagramSchema, DiagramStorage, MemoryStorage};

#[test]
fn a_store_shared_by_a_handle_saves_through_it() {
    let storage = Rc::new(MemoryStorage::default());
    assert!(DiagramStorage::save_diagram(&storage, "a", &DiagramSchema::default()).is_ok());
    assert_eq!(storage.saves(), 1);
    assert!(storage.load_diagram("a").is_some());
}

#[test]
fn each_delete_is_counted() {
    let storage = MemoryStorage::default();
    assert!(storage.delete_diagram("a").is_ok());
    assert!(storage.delete_diagram("b").is_ok());
    assert_eq!(storage.deletes(), 2);
}

#[test]
fn a_store_nested_deeper_than_the_parser_reads_is_never_replaced() {
    use crate::rig::{rig_with, sample_entry};
    use logic_diagram::{STORAGE_KEY, StorageFailure};

    let deep = format!("[{}{}]", "[".repeat(200), "]".repeat(200));
    let text = format!(
        r#"{{"diagrams":{{"a":{{"tables":[],"relationships":[],"x":{deep}}}}},"index":[]}}"#
    );
    let rig = rig_with(&[(STORAGE_KEY, &text)]);
    assert_eq!(rig.storage.load_index().len(), 0);
    assert_eq!(
        rig.storage.save_index(&[sample_entry()]),
        Err(StorageFailure::Unavailable)
    );
    assert_eq!(rig.text.snapshot()[STORAGE_KEY], text);
    assert!(
        !rig.text
            .snapshot()
            .contains_key("csr-dev-tools-db-diagrams-corrupt-backup")
    );
}

#[test]
fn a_store_with_a_number_beyond_f64_is_never_replaced() {
    use crate::rig::{rig_with, sample_entry};
    use logic_diagram::{STORAGE_KEY, StorageFailure};

    // `JSON.parse` reads 1e400 as Infinity; the parser here refuses it.
    let text = r#"{"diagrams":{"a":{"tables":[{"id":"t","name":"n","position":{"x":1e400,"y":0},"columns":[]}],"relationships":[]}},"index":[]}"#;
    let rig = rig_with(&[(STORAGE_KEY, text)]);
    assert_eq!(rig.storage.load_index().len(), 0);
    assert_eq!(
        rig.storage.save_index(&[sample_entry()]),
        Err(StorageFailure::Unavailable)
    );
    assert_eq!(rig.text.snapshot()[STORAGE_KEY], text);
    assert_eq!(rig.backup(), None);
}

/// A diagram whose one column holds `levels` arrays inside each other.
fn nested(levels: usize) -> DiagramSchema {
    let mut schema = crate::rig::sample_schema();
    let mut value = serde_json::json!(1);
    for _ in 0..levels {
        value = serde_json::json!([value]);
    }
    schema.tables[0].columns[0]
        .extra
        .insert("nested".to_owned(), value);
    schema
}

#[test]
fn a_save_that_the_next_read_would_refuse_is_not_made() {
    use crate::rig::{rig_with, sample_entry};
    use logic_diagram::{STORAGE_KEY, StorageFailure};

    let rig = rig_with(&[]);
    assert!(rig.storage.save_diagram("keep", &nested(10)).is_ok());
    assert!(rig.storage.save_index(&[sample_entry()]).is_ok());
    let before = rig.text.snapshot()[STORAGE_KEY].clone();
    // Alone the diagram is within the parser's 128 levels; inside the store it is not.
    assert_eq!(
        rig.storage.save_diagram("deep", &nested(125)),
        Err(StorageFailure::Unavailable)
    );
    assert_eq!(rig.text.snapshot()[STORAGE_KEY], before);
    assert_eq!(rig.storage.load_index().len(), 2);
    assert!(rig.storage.save_diagram("deep", &nested(100)).is_ok());
    assert!(rig.storage.load_diagram("deep").is_some());
    assert_eq!(rig.storage.load_index().len(), 3);
}
