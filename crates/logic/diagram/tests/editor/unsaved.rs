//! `editor.persistence.spec.ts` › "`DiagramEditor` remembers a failed autosave"
//! (#826). The editor has no timer, so "no retry in a loop" is that nothing but
//! a call of the caller's makes an attempt.

use std::rc::Rc;

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DiagramStorage, StorageFailure, StorageStatus};

use crate::rig::{Flaky, Rig, counter, flaky_rig, users_schema};

fn table(name: &str) -> NewTable {
    NewTable {
        name: name.into(),
        position: None,
    }
}

/// `d1` open with an edit that the save of it refused for lack of room.
fn failed() -> (Rig, Rc<Flaky>, Rc<logic_diagram::MemoryStorage>) {
    let (mut rig, flaky, memory) = flaky_rig();
    rig.editor.load_diagram("d1");
    flaky.fail_saves(Some(StorageFailure::Full));
    rig.editor.add_table(table("orders"));
    rig.editor.flush();
    (rig, flaky, memory)
}

fn tables_of(memory: &logic_diagram::MemoryStorage, id: &str) -> Option<usize> {
    memory.load_diagram(id).map(|schema| schema.tables.len())
}

#[test]
fn a_failed_save_leaves_the_edit_unsaved_and_the_status_full() {
    let (rig, flaky, memory) = failed();
    assert_eq!(flaky.attempts(), 1);
    assert!(rig.editor.autosave_pending());
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
    assert_eq!(tables_of(&memory, "d1"), Some(1));
}

#[test]
fn the_status_is_not_ok_after_a_later_write_of_something_else() {
    let (mut rig, _, memory) = failed();
    rig.editor.rename_diagram("d2", "Renamed");
    assert_eq!(memory.load_index()[1].name, "Renamed");
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
}

#[test]
fn nothing_retries_on_its_own() {
    let (rig, flaky, _) = failed();
    let _ = (rig.editor.document(), rig.editor.list_diagrams());
    assert_eq!(flaky.attempts(), 1);
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
}

#[test]
fn the_next_edit_makes_a_save_due_that_works() {
    let (mut rig, flaky, memory) = failed();
    flaky.fail_saves(None);
    rig.editor.add_table(table("items"));
    assert!(rig.editor.autosave_pending());
    rig.editor.flush();
    assert_eq!(tables_of(&memory, "d1"), Some(3));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn a_flush_retries() {
    let (mut rig, flaky, memory) = failed();
    flaky.fail_saves(None);
    rig.editor.flush();
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn a_flush_that_fails_again_stays_unsaved() {
    let (mut rig, flaky, _) = failed();
    rig.editor.flush();
    assert_eq!(flaky.attempts(), 2);
    assert!(rig.editor.autosave_pending());
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
}

#[test]
fn the_next_lifecycle_call_retries_before_the_document_is_replaced() {
    let (mut rig, flaky, memory) = failed();
    flaky.fail_saves(None);
    rig.editor.load_diagram("d2");
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d2"));
}

#[test]
fn a_successful_rename_of_another_diagram_retries() {
    let (mut rig, flaky, memory) = failed();
    flaky.fail_saves(None);
    rig.editor.rename_diagram("d2", "Renamed");
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
}

#[test]
fn a_successful_rename_of_the_open_diagram_retries_under_its_new_name() {
    let (mut rig, flaky, memory) = failed();
    flaky.fail_saves(None);
    rig.editor.rename_diagram("d1", "Renamed");
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(memory.load_index()[0].name, "Renamed");
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
}

#[test]
fn deleting_another_diagram_retries_once_it_has_freed_room() {
    let (mut rig, flaky, memory) = failed();
    flaky.fail_saves(None);
    rig.editor.delete_diagram("d2");
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
}

#[test]
fn a_delete_that_fails_to_make_room_does_not_hide_the_failed_save() {
    let (mut rig, _, memory) = failed();
    memory.fail_writes(Some(StorageFailure::Unavailable));
    rig.editor.delete_diagram("d2");
    assert_eq!(rig.editor.storage_status(), StorageStatus::Unavailable);
    assert!(rig.editor.autosave_pending());
    memory.fail_writes(None);
    assert_eq!(memory.load_index().len(), 2);
}

#[test]
fn loading_the_open_diagram_again_keeps_it_with_its_edit() {
    let (mut rig, _, _) = failed();
    rig.editor.load_diagram("d1");
    assert_eq!(rig.editor.document().table_order.len(), 2);
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
    assert!(rig.editor.autosave_pending());
}

#[test]
fn navigating_away_from_a_failed_save_still_tells_the_user() {
    let (mut rig, _, memory) = failed();
    let (told, bump) = counter();
    rig.editor.subscribe_to_index(move |_| bump());
    rig.editor.load_diagram("d2");
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d2"));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
    assert!(told.get() > 0);
    assert!(!rig.editor.autosave_pending());
    assert_eq!(tables_of(&memory, "d1"), Some(1));
}

#[test]
fn a_failed_save_is_not_carried_over_to_a_json_import() {
    let (mut rig, flaky, _) = failed();
    let exported = serde_json::to_value(users_schema()).unwrap();
    assert!(rig.editor.load_from_exported_json(&exported, "Imported"));
    flaky.fail_saves(None);
    rig.editor.rename_diagram("d2", "Renamed");
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
}

#[test]
fn a_deleted_diagram_is_not_written_back_after_a_failed_save() {
    let (mut rig, flaky, memory) = failed();
    flaky.fail_saves(None);
    rig.editor.delete_diagram("d1");
    rig.editor.flush();
    assert_eq!(memory.load_diagram("d1"), None);
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn a_delete_of_the_open_diagram_that_fails_keeps_the_edit() {
    let (mut rig, _, memory) = failed();
    memory.fail_writes(Some(StorageFailure::Unavailable));
    rig.editor.delete_diagram("d1");
    assert!(rig.editor.autosave_pending());
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d1"));
    assert_eq!(rig.editor.document().table_order.len(), 2);
}

#[test]
fn a_new_diagram_that_could_not_be_saved_keeps_its_id_for_the_retry() {
    let (mut rig, flaky, memory) = flaky_rig();
    rig.editor.new_diagram();
    flaky.fail_saves(Some(StorageFailure::Unavailable));
    rig.editor.add_table(table("orders"));
    rig.editor.flush();
    assert_eq!(rig.editor.storage_status(), StorageStatus::Unavailable);
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("id-1"));
    flaky.fail_saves(None);
    rig.editor.flush();
    assert_eq!(tables_of(&memory, "id-1"), Some(1));
    assert_eq!(memory.load_index().len(), 3);
}

#[test]
fn a_dispose_with_a_failed_save_due_saves_nothing_more() {
    let (mut rig, flaky, _) = failed();
    rig.editor.dispose();
    flaky.fail_saves(None);
    rig.editor.flush();
    assert_eq!(flaky.attempts(), 1);
}
