//! `DiagramEditor autosave`, with the caller's timer in the editor's place.

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DiagramStorage, StorageStatus};

use crate::rig::{counter, rig, saved};

fn new_table(name: &str) -> NewTable {
    NewTable {
        name: name.into(),
        position: None,
    }
}

#[test]
fn a_change_makes_a_save_due_and_the_timer_does_it() {
    let (mut rig, memory) = rig();
    rig.editor.add_table(new_table("users"));
    assert!(rig.editor.autosave_pending());
    assert_eq!(memory.saves(), 0);
    rig.editor.flush();
    assert_eq!(memory.saves(), 1);
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn rapid_changes_are_one_save() {
    let (mut rig, memory) = rig();
    rig.editor.add_table(new_table("users"));
    rig.editor.add_table(new_table("orders"));
    assert_eq!(memory.saves(), 0);
    rig.editor.flush();
    rig.editor.flush();
    assert_eq!(memory.saves(), 1);
}

#[test]
fn the_first_save_makes_an_id_that_the_next_saves_use() {
    let (mut rig, memory) = rig();
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("id-1"));
    assert!(memory.load_diagram("id-1").is_some());
    let table = rig.editor.document().table_order[0].clone();
    rig.editor.rename_table(&table, "people");
    rig.editor.flush();
    assert_eq!(memory.saves(), 2);
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("id-1"));
}

#[test]
fn the_subscribers_are_told_of_the_id_a_save_makes() {
    let (mut rig, _) = rig();
    rig.editor.add_table(new_table("users"));
    let (count, bump) = counter();
    rig.editor.subscribe(move |_| bump());
    rig.editor.flush();
    assert_eq!(count.get(), 1);
    rig.editor.set_diagram_name("Named");
    rig.editor.flush();
    assert_eq!(count.get(), 2);
}

#[test]
fn a_save_writes_the_index_entry_with_the_table_count_and_the_time_of_the_clock() {
    let (mut rig, memory) = rig();
    rig.editor.set_diagram_name("Shop");
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    let index = memory.load_index();
    assert_eq!(index.len(), 1);
    let entry = &index[0];
    assert_eq!(
        (entry.id.as_str(), entry.name.as_str(), entry.table_count),
        ("id-1", "Shop", 1)
    );
    assert_eq!(entry.created_at, "2026-05-14T00:00:00Z");
    assert_eq!(entry.updated_at, "2026-05-14T00:00:00Z");
}

#[test]
fn later_saves_keep_created_at_and_move_updated_at() {
    let (mut rig, memory) = rig();
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    *rig.now.borrow_mut() = "2026-05-15T00:00:00Z".to_owned();
    rig.editor.add_table(new_table("orders"));
    rig.editor.flush();
    let entry = &memory.load_index()[0];
    assert_eq!(entry.created_at, "2026-05-14T00:00:00Z");
    assert_eq!(entry.updated_at, "2026-05-15T00:00:00Z");
    assert_eq!(entry.table_count, 2);
}

#[test]
fn a_diagram_with_no_id_and_no_tables_is_not_saved() {
    let (mut rig, memory) = rig();
    rig.editor.set_diagram_name("Something");
    rig.editor.flush();
    assert_eq!(memory.saves(), 0);
    assert_eq!(rig.editor.document().diagram_id, None);
}

#[test]
fn a_diagram_with_an_id_and_no_tables_is_saved() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "X", "")]);
    rig.editor.load_diagram("d1");
    let table = rig.editor.document().table_order[0].clone();
    rig.editor.delete_table(&table);
    rig.editor.flush();
    assert_eq!(memory.saves(), 2);
    assert_eq!(memory.load_index()[0].table_count, 0);
}

#[test]
fn opening_a_diagram_asks_for_no_save() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "X", "2026-05-01T00:00:00Z")]);
    let before = memory.saves();
    rig.editor.load_diagram("d1");
    rig.editor.bootstrap();
    rig.editor.flush();
    assert_eq!(memory.saves(), before);
}

#[test]
fn flushing_with_nothing_due_saves_nothing() {
    let (mut rig, memory) = rig();
    rig.editor.flush();
    assert_eq!(memory.saves(), 0);
}

#[test]
fn a_disposed_editor_saves_nothing_and_tells_no_one() {
    let (mut rig, memory) = rig();
    let (count, bump) = counter();
    rig.editor.subscribe(move |_| bump());
    rig.editor.add_table(new_table("users"));
    assert_eq!(count.get(), 1);
    rig.editor.dispose();
    rig.editor.flush();
    rig.editor.add_table(new_table("again"));
    assert_eq!((memory.saves(), count.get()), (0, 1));
}

#[test]
fn the_index_subscribers_are_told_once_after_a_save() {
    let (mut rig, _) = rig();
    let (count, bump) = counter();
    rig.editor.subscribe_to_index(move |_| bump());
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    assert_eq!(count.get(), 1);
}

#[test]
fn a_save_writes_the_schema_and_the_index_in_one_call() {
    let (mut rig, memory) = rig();
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    assert!(memory.load_diagram("id-1").is_some());
    assert_eq!(memory.load_index().len(), 1);
    assert_eq!(memory.saves(), 1);
    assert_eq!(memory.deletes(), 0);
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
}
