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
