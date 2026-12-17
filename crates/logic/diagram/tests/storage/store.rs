//! `codecs/storage.spec.ts` but for the damaged store.

use logic_diagram::{DiagramStorage, STORAGE_KEY, StorageFailure};
use serde_json::{Value, json};

use crate::rig::{rig_seeded, rig_with, sample_entry, sample_schema};

fn value_of<T: serde::Serialize>(item: &T) -> Value {
    serde_json::to_value(item).unwrap()
}

fn schema_value() -> Value {
    value_of(&sample_schema())
}

#[test]
fn there_is_no_index_when_there_is_no_store() {
    assert_eq!(rig_with(&[]).storage.load_index().len(), 0);
}

#[test]
fn the_index_of_the_store_is_read() {
    let index = json!([value_of(&sample_entry())]);
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": index }));
    assert_eq!(rig.storage.load_index(), [sample_entry()]);
}

#[test]
fn text_that_is_not_json_has_no_index() {
    let index = rig_with(&[(STORAGE_KEY, "invalid-json")])
        .storage
        .load_index();
    assert_eq!(index.len(), 0);
}

#[test]
fn saving_the_index_keeps_the_diagrams() {
    let rig = rig_seeded(&json!({ "diagrams": { "diagram-1": schema_value() }, "index": [] }));
    rig.storage.save_index(&[sample_entry()]).unwrap();
    let stored = rig.stored();
    assert_eq!(stored["index"], json!([value_of(&sample_entry())]));
    assert_eq!(stored["diagrams"]["diagram-1"], schema_value());
}

#[test]
fn a_diagram_that_is_not_there_is_not_read() {
    assert_eq!(rig_with(&[]).storage.load_diagram("nonexistent"), None);
}

#[test]
fn a_diagram_is_read_from_the_store() {
    let rig = rig_seeded(&json!({ "diagrams": { "diagram-1": schema_value() }, "index": [] }));
    assert_eq!(rig.storage.load_diagram("diagram-1"), Some(sample_schema()));
}

#[test]
fn a_diagram_is_saved_in_the_store_beside_the_others() {
    let rig = rig_seeded(&json!({ "diagrams": { "diagram-1": schema_value() }, "index": [] }));
    rig.storage
        .save_diagram("diagram-2", &sample_schema())
        .unwrap();
    let stored = rig.stored();
    assert_eq!(stored["diagrams"]["diagram-1"], schema_value());
    assert_eq!(stored["diagrams"]["diagram-2"], schema_value());
}

#[test]
fn a_diagram_is_saved_with_whole_coordinates_as_whole_numbers() {
    let rig = rig_with(&[]);
    let mut schema = sample_schema();
    schema.tables[0].position = logic_diagram::Position { x: 40.0, y: -12.5 };
    rig.storage.save_diagram("d", &schema).unwrap();
    let text = rig.text.text(STORAGE_KEY).unwrap();
    assert!(text.contains(r#""position":{"x":40,"y":-12.5}"#), "{text}");
    assert_eq!(rig.storage.load_diagram("d"), Some(schema));
}

#[test]
fn a_deleted_diagram_is_gone_from_the_diagrams_and_the_index() {
    let rig = rig_seeded(
        &json!({ "diagrams": { "diagram-1": schema_value() }, "index": [value_of(&sample_entry())] }),
    );
    rig.storage.delete_diagram("diagram-1").unwrap();
    assert_eq!(rig.stored()["diagrams"], json!({}));
    assert_eq!(rig.stored()["index"], json!([]));
}

#[test]
fn deleting_a_diagram_that_is_not_there_changes_nothing_else() {
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [] }));
    rig.storage.delete_diagram("nonexistent").unwrap();
    assert_eq!(rig.stored(), json!({ "diagrams": {}, "index": [] }));
}

#[test]
fn deleting_a_diagram_keeps_the_order_of_the_others() {
    let rig = rig_seeded(&json!({ "diagrams": { "b": {}, "a": {}, "c": {} }, "index": [] }));
    rig.storage.delete_diagram("a").unwrap();
    let text = rig.text.text(STORAGE_KEY).unwrap();
    assert!(text.starts_with(r#"{"diagrams":{"b":{},"c":{}}"#), "{text}");
}

#[test]
fn a_diagram_and_its_index_entry_are_saved_in_one_read_and_one_write() {
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [] }));
    let (reads, writes) = (rig.text.reads(), rig.text.writes());
    let entry = |_: Option<&logic_diagram::DiagramIndexEntry>| sample_entry();
    let index = rig
        .storage
        .save_diagram_with_index("diagram-1", &sample_schema(), &entry)
        .unwrap();
    assert_eq!(
        (rig.text.reads() - reads, rig.text.writes() - writes),
        (1, 1)
    );
    assert_eq!(rig.stored()["diagrams"]["diagram-1"], schema_value());
    assert_eq!(rig.stored()["index"], json!([value_of(&sample_entry())]));
    assert_eq!(index, [sample_entry()]);
}

#[test]
fn the_entry_a_diagram_had_is_given_so_that_created_at_stays() {
    let first = sample_entry();
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [value_of(&first)] }));
    let entry =
        |previous: Option<&logic_diagram::DiagramIndexEntry>| logic_diagram::DiagramIndexEntry {
            created_at: previous.map_or_else(
                || "2026-02-02T00:00:00.000Z".into(),
                |entry| entry.created_at.clone(),
            ),
            updated_at: "2026-02-02T00:00:00.000Z".into(),
            ..sample_entry()
        };
    let index = rig
        .storage
        .save_diagram_with_index("diagram-1", &sample_schema(), &entry)
        .unwrap();
    assert_eq!(index.len(), 1);
    assert_eq!(index[0].created_at, first.created_at);
    assert_eq!(index[0].updated_at, "2026-02-02T00:00:00.000Z");
}

#[test]
fn an_entry_of_another_diagram_goes_to_the_end_of_the_index() {
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [value_of(&sample_entry())] }));
    let entry = |previous: Option<&logic_diagram::DiagramIndexEntry>| {
        assert!(previous.is_none());
        logic_diagram::DiagramIndexEntry {
            id: "other".into(),
            ..sample_entry()
        }
    };
    let index = rig
        .storage
        .save_diagram_with_index("other", &sample_schema(), &entry)
        .unwrap();
    assert_eq!(
        index.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
        ["diagram-1", "other"]
    );
}

#[test]
fn a_write_that_the_quota_refuses_is_full_and_leaves_the_store_as_it_was() {
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [value_of(&sample_entry())] }));
    let before = rig.text.text(STORAGE_KEY);
    rig.text.fail_writes(Some(StorageFailure::Full));
    let entry = |_: Option<&logic_diagram::DiagramIndexEntry>| sample_entry();
    let failed = rig
        .storage
        .save_diagram_with_index("diagram-2", &sample_schema(), &entry);
    assert_eq!(failed, Err(StorageFailure::Full));
    assert_eq!(rig.text.text(STORAGE_KEY), before);
}

#[test]
fn storage_that_cannot_be_read_looks_empty() {
    let rig = rig_seeded(&json!({ "diagrams": { "diagram-1": schema_value() }, "index": [] }));
    rig.text.block_reads(true);
    assert_eq!(rig.storage.load_index().len(), 0);
    assert_eq!(rig.storage.load_diagram("diagram-1"), None);
}

#[test]
fn storage_that_cannot_be_read_is_never_written() {
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [] }));
    rig.text.block_reads(true);
    let writes = rig.text.writes();
    let entry = |_: Option<&logic_diagram::DiagramIndexEntry>| sample_entry();
    let results = [
        rig.storage.save_diagram("diagram-1", &sample_schema()),
        rig.storage.save_index(&[]),
        rig.storage.delete_diagram("diagram-1"),
        rig.storage
            .save_diagram_with_index("diagram-1", &sample_schema(), &entry)
            .map(|_| ()),
    ];
    assert!(
        results
            .iter()
            .all(|result| *result == Err(StorageFailure::Unavailable))
    );
    assert_eq!(rig.text.writes(), writes);
}

#[test]
fn a_store_with_no_diagrams_object_is_unreadable_and_has_nothing() {
    let rig = rig_seeded(&json!({ "index": [value_of(&sample_entry())] }));
    assert_eq!(rig.storage.load_diagram("diagram-1"), None);
    assert_eq!(rig.storage.load_index().len(), 0);
}

#[test]
fn a_store_with_a_list_of_diagrams_is_unreadable() {
    let rig = rig_seeded(&json!({ "diagrams": [], "index": [] }));
    assert_eq!(rig.storage.load_diagram("0"), None);
}

#[test]
fn an_unreadable_store_is_copied_before_the_first_write_replaces_it() {
    let rig = rig_with(&[(STORAGE_KEY, "not-json")]);
    rig.storage
        .save_diagram("diagram-1", &sample_schema())
        .unwrap();
    assert_eq!(rig.backup().as_deref(), Some("not-json"));
    assert_eq!(rig.stored()["diagrams"]["diagram-1"], schema_value());
}

#[test]
fn a_copy_that_is_there_is_not_replaced_by_the_next_unreadable_store() {
    let rig = rig_with(&[
        (STORAGE_KEY, "second"),
        (logic_diagram::BACKUP_KEY, "first"),
    ]);
    rig.storage.save_index(&[]).unwrap();
    assert_eq!(rig.backup().as_deref(), Some("first"));
}

#[test]
fn a_write_that_cannot_copy_the_store_does_not_replace_it() {
    let rig = rig_with(&[(STORAGE_KEY, "not-json")]);
    rig.text.fail_writes(Some(StorageFailure::Full));
    assert_eq!(rig.storage.save_index(&[]), Err(StorageFailure::Full));
    assert_eq!(rig.text.text(STORAGE_KEY).as_deref(), Some("not-json"));
}

#[test]
fn a_half_emoji_in_a_name_does_not_make_the_store_unreadable() {
    let text = r#"{"diagrams":{},"index":[{"id":"d","name":"half \ud83d emoji"}]}"#;
    let rig = rig_with(&[(STORAGE_KEY, text)]);
    assert_eq!(rig.storage.load_index()[0].name, "half \u{fffd} emoji");
    assert_eq!(rig.backup(), None);
}

#[test]
fn the_generated_id_is_the_one_the_caller_made() {
    assert_eq!(rig_with(&[]).storage.generate_id(), "generated");
}
