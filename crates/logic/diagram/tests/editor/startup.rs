//! `editor.store-edges.spec.ts` › "bootstrap with an entry whose diagram is
//! gone" and "syncDbmlFromDiagram after a draft with errors" (#835), and how
//! the start-up fallback meets the #826 work: a pending edit, a failed save and
//! an index entry that has fields the types do not name.

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DiagramDocument, StorageFailure, StorageStatus};
use serde_json::{Value, json};

use crate::rig::{counter, rig, stored_rig, stored_value};

fn diagram(names: &[&str]) -> Value {
    let tables: Vec<Value> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            json!({
                "columns": [{
                    "constraints": { "isForeignKey": false, "isNullable": false, "isPrimaryKey": true, "isUnique": false },
                    "id": format!("c{i}"),
                    "name": "id",
                    "type": "INT"
                }],
                "id": format!("t{i}"),
                "name": name,
                "position": { "x": 0, "y": 0 }
            })
        })
        .collect();
    json!({ "relationships": [], "tables": tables })
}

fn entry_json(id: &str, updated_at: &str) -> Value {
    json!({
        "createdAt": "2026-01-01T00:00:00Z",
        "id": id,
        "name": id,
        "tableCount": 1,
        "updatedAt": updated_at
    })
}

/// `old` is saved, `gone` is the newest entry and has no diagram.
fn gone_seed() -> Value {
    json!({
        "diagrams": { "old": diagram(&["users", "posts"]) },
        "index": [entry_json("old", "2026-05-01T00:00:00Z"), entry_json("gone", "2026-05-10T00:00:00Z")]
    })
}

fn text_of(text: &logic_diagram::MemoryTextStore) -> String {
    text.text(logic_diagram::STORAGE_KEY).unwrap_or_default()
}

#[test]
fn the_newest_entry_that_has_a_diagram_is_opened_and_nothing_is_written() {
    let (mut rig, text) = stored_rig(&gone_seed());
    let before = text_of(&text);
    rig.editor.bootstrap();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("old"));
    assert_eq!(rig.editor.document().table_order, ["t0", "t1"]);
    assert!(!rig.editor.autosave_pending());
    rig.editor.flush();
    assert_eq!(text.writes(), 0);
    assert_eq!(text_of(&text), before);
}

#[test]
fn the_entries_are_tried_from_the_newest_to_the_oldest() {
    let seed = json!({
        "diagrams": { "a": diagram(&["a"]), "b": diagram(&["b"]) },
        "index": [
            entry_json("a", "2026-05-01T00:00:00Z"),
            entry_json("gone2", "2026-05-09T00:00:00Z"),
            entry_json("b", "2026-05-02T00:00:00Z"),
            entry_json("gone1", "2026-05-10T00:00:00Z"),
        ]
    });
    let (mut rig, _) = stored_rig(&seed);
    rig.editor.bootstrap();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("b"));
}

#[test]
fn of_entries_saved_at_the_same_time_the_first_listed_that_has_a_diagram_is_opened() {
    let seed = json!({
        "diagrams": { "b": diagram(&["b"]), "c": diagram(&["c"]) },
        "index": [
            entry_json("gone", "same"),
            entry_json("b", "same"),
            entry_json("c", "same"),
        ]
    });
    let (mut rig, _) = stored_rig(&seed);
    rig.editor.bootstrap();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("b"));
}

#[test]
fn with_no_diagram_behind_any_entry_it_is_as_with_an_empty_store() {
    let seed = json!({ "diagrams": {}, "index": [entry_json("gone", "2026-05-10T00:00:00Z")] });
    let (mut rig, text) = stored_rig(&seed);
    let before = text_of(&text);
    let (told, bump) = counter();
    rig.editor.subscribe(move |_| bump());
    rig.editor.bootstrap();
    assert_eq!(told.get(), 0);
    assert_eq!(rig.editor.document(), &DiagramDocument::default());
    assert_eq!(text_of(&text), before);
    assert_eq!(rig.editor.list_diagrams().len(), 1);
}

#[test]
fn both_entries_are_still_listed() {
    let (mut rig, _) = stored_rig(&gone_seed());
    rig.editor.bootstrap();
    let ids: Vec<_> = rig
        .editor
        .list_diagrams()
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, ["old", "gone"]);
}

/// The lost entry keeps what it has, fields the types do not name included,
/// when the older diagram is edited and saved: only its own entry is written.
#[test]
fn the_entry_without_a_diagram_is_left_as_it_is_when_the_older_one_is_saved() {
    let mut seed = gone_seed();
    seed["index"][1]["star"] = json!(true);
    seed["index"][0]["note"] = json!({ "pinned": [1] });
    let (mut rig, text) = stored_rig(&seed);
    rig.editor.bootstrap();
    rig.editor.add_table(NewTable {
        name: "orders".into(),
        position: None,
    });
    *rig.now.borrow_mut() = "2026-06-01T00:00:00Z".to_owned();
    rig.editor.flush();
    let index = stored_value(&text)["index"].clone();
    assert_eq!(index[1], seed["index"][1]);
    assert_eq!(index[0]["note"], json!({ "pinned": [1] }));
    assert_eq!(index[0]["tableCount"], 3);
    assert_eq!(index[0]["updatedAt"], "2026-06-01T00:00:00Z");
    assert_eq!(index[0]["createdAt"], "2026-01-01T00:00:00Z");
}

/// An edit made before start-up finished is saved first, as for any other
/// call that replaces the document, and the lost entry is still untouched.
#[test]
fn a_pending_edit_is_saved_before_the_fallback_diagram_opens() {
    let (mut rig, text) = stored_rig(&gone_seed());
    rig.editor.add_table(NewTable {
        name: "early".into(),
        position: None,
    });
    rig.editor.bootstrap();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("old"));
    let store = stored_value(&text);
    assert_eq!(store["index"][2]["id"], "minted");
    assert_eq!(store["index"][2]["tableCount"], 1);
    assert_eq!(store["index"][1], gone_seed()["index"][1]);
    assert!(!rig.editor.autosave_pending());
}

/// With no diagram to open, the edit is neither saved nor dropped.
#[test]
fn a_pending_edit_stays_when_no_entry_has_a_diagram() {
    let seed = json!({ "diagrams": {}, "index": [entry_json("gone", "2026-05-10T00:00:00Z")] });
    let (mut rig, text) = stored_rig(&seed);
    rig.editor.add_table(NewTable {
        name: "early".into(),
        position: None,
    });
    rig.editor.bootstrap();
    assert_eq!(text.writes(), 0);
    assert!(rig.editor.autosave_pending());
    assert_eq!(rig.editor.document().table_order.len(), 1);
}

/// A save that failed is not carried over to the diagram opened: the status
/// stays said, and nothing is written for the entry without a diagram.
#[test]
fn a_failed_save_before_start_up_is_dropped_but_reported() {
    let (mut rig, text) = stored_rig(&gone_seed());
    text.fail_writes(Some(StorageFailure::Full));
    rig.editor.add_table(NewTable {
        name: "early".into(),
        position: None,
    });
    rig.editor.bootstrap();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("old"));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
    assert!(!rig.editor.autosave_pending());
    text.fail_writes(None);
    rig.editor.flush();
    let store = stored_value(&text);
    assert_eq!(store["index"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        store["diagrams"].as_object().map(serde_json::Map::len),
        Some(1)
    );
}

#[test]
fn opening_the_fallback_is_not_an_edit_and_a_later_flush_saves_nothing() {
    let (mut rig, text) = stored_rig(&gone_seed());
    rig.editor.bootstrap();
    rig.editor.flush();
    assert_eq!(text.writes(), 0);
}

#[test]
fn sync_from_diagram_clears_the_errors_of_the_draft_it_replaces() {
    let (mut rig, _) = rig();
    rig.editor.add_table(NewTable {
        name: "users".into(),
        position: None,
    });
    rig.editor.set_dbml_text("not dbml");
    rig.editor.apply_dbml_now();
    assert_ne!(rig.editor.document().dbml_errors, []);
    rig.editor.sync_dbml_from_diagram();
    assert_eq!(rig.editor.document().dbml_errors, []);
    assert!(rig.editor.document().dbml_text.contains("users"));
}

#[test]
fn the_errors_stay_cleared_when_the_pending_parse_of_the_draft_runs_afterwards() {
    let (mut rig, _) = rig();
    rig.editor.add_table(NewTable {
        name: "users".into(),
        position: None,
    });
    rig.editor.set_dbml_text("not dbml");
    rig.editor.sync_dbml_from_diagram();
    // The panel's timer fires after the sync and parses what the text is now.
    rig.editor.apply_dbml_now();
    assert_eq!(rig.editor.document().dbml_errors, []);
}
