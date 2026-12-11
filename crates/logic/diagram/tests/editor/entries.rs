//! `editor.persistence.spec.ts` › "`DiagramEditor` index entries" (#826): a field
//! the types do not name is kept (ADR-0032 decision 1), so a rollback to `main`
//! reads what this build saved.

use std::rc::Rc;

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{
    DiagramCodecs, DiagramEditor, DiagramIndexEntry, DiagramStorage, EditorParts, Extra,
    MemoryTextStore, STORAGE_KEY, SequentialMinters, StorageFailure, StoredDiagrams,
};
use serde_json::{Value, json};

use crate::rig::{rig, users_schema};

fn with_star() -> DiagramIndexEntry {
    let mut extra = Extra::new();
    extra.insert("star".into(), Value::Bool(true));
    extra.insert("note".into(), json!({ "pinned": [1, 2] }));
    DiagramIndexEntry {
        created_at: "2026-05-01T00:00:00Z".into(),
        id: "d1".into(),
        name: "One".into(),
        table_count: 1,
        updated_at: String::new(),
        extra,
    }
}

fn orders() -> NewTable {
    NewTable {
        name: "orders".into(),
        position: None,
    }
}

#[test]
fn an_autosave_keeps_the_fields_the_types_do_not_name() {
    let (mut rig, memory) = rig();
    memory.save_diagram("d1", &users_schema()).unwrap();
    memory.save_index(&[with_star()]).unwrap();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.flush();
    assert_eq!(
        memory.load_index(),
        [DiagramIndexEntry {
            table_count: 2,
            updated_at: "2026-05-14T00:00:00Z".into(),
            ..with_star()
        }]
    );
}

#[test]
fn the_fields_survive_the_localstorage_value_and_main_reads_them_back() {
    let text = Rc::new(MemoryTextStore::default());
    let storage = StoredDiagrams::new(Rc::clone(&text), || "minted".to_owned());
    storage.save_diagram("d1", &users_schema()).unwrap();
    storage.save_index(&[with_star()]).unwrap();
    let mut editor = DiagramEditor::new(EditorParts {
        storage: Box::new(storage),
        codecs: Box::new(DiagramCodecs),
        minters: Box::new(SequentialMinters::default()),
        clock: Box::new(|| "2026-06-01T00:00:00Z".to_owned()),
    });
    editor.load_diagram("d1");
    editor.add_table(orders());
    editor.flush();
    let stored: Value = serde_json::from_str(&text.text(STORAGE_KEY).unwrap()).unwrap();
    // The entry as `main`'s `restoreIndex` keeps it: its named fields, then the rest.
    assert_eq!(
        stored["index"],
        json!([{
            "createdAt": "2026-05-01T00:00:00Z",
            "id": "d1",
            "name": "One",
            "tableCount": 2,
            "updatedAt": "2026-06-01T00:00:00Z",
            "star": true,
            "note": { "pinned": [1, 2] },
        }])
    );
}

#[test]
fn a_rename_keeps_them_too() {
    let (mut rig, memory) = rig();
    memory.save_index(&[with_star()]).unwrap();
    rig.editor.rename_diagram("d1", "Two");
    assert_eq!(
        memory.load_index(),
        [DiagramIndexEntry {
            name: "Two".into(),
            ..with_star()
        }]
    );
}

#[test]
fn a_rename_whose_write_fails_changes_nothing_stored() {
    let (mut rig, memory) = rig();
    memory.save_index(&[with_star()]).unwrap();
    memory.fail_writes(Some(StorageFailure::Full));
    rig.editor.rename_diagram("d1", "Two");
    assert_eq!(memory.load_index(), [with_star()]);
}
