//! `DiagramEditor storage failures`.

use std::cell::RefCell;
use std::rc::Rc;

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DiagramIndexEntry, DiagramStorage, StorageFailure, StorageStatus};

use crate::rig::{rig, saved};

fn new_table(name: &str) -> NewTable {
    NewTable {
        name: name.into(),
        position: None,
    }
}

#[test]
fn a_save_that_fails_does_not_panic_and_the_document_stays() {
    let (mut rig, memory) = rig();
    memory.fail_writes(Some(StorageFailure::Full));
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    assert_eq!(rig.editor.document().table_order.len(), 1);
}

#[test]
fn the_reason_is_the_status_and_the_index_subscribers_are_told() {
    let (mut rig, memory) = rig();
    let told = Rc::new(RefCell::new(Vec::<Vec<DiagramIndexEntry>>::new()));
    let sink = told.clone();
    rig.editor
        .subscribe_to_index(move |index| sink.borrow_mut().push(index.to_vec()));
    memory.fail_writes(Some(StorageFailure::Full));
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
    assert_eq!(told.borrow().len(), 1);
}

#[test]
fn the_status_clears_on_the_next_save_that_works() {
    let (mut rig, memory) = rig();
    memory.fail_writes(Some(StorageFailure::Unavailable));
    rig.editor.add_table(new_table("users"));
    rig.editor.flush();
    assert_eq!(rig.editor.storage_status(), StorageStatus::Unavailable);
    memory.fail_writes(None);
    rig.editor.add_table(new_table("orders"));
    rig.editor.flush();
    assert_eq!(rig.editor.storage_status(), StorageStatus::Ok);
    let index = memory.load_index();
    assert_eq!((index.len(), index[0].table_count), (1, 2));
}

#[test]
fn a_rename_and_a_delete_that_fail_are_a_status_and_change_nothing_else() {
    let (mut rig, memory) = rig();
    saved(&memory, &[("d1", "X", "")]);
    rig.editor.load_diagram("d1");
    memory.fail_writes(Some(StorageFailure::Full));
    rig.editor.rename_diagram("d1", "Y");
    assert_eq!(rig.editor.storage_status(), StorageStatus::Full);
    assert_eq!(rig.editor.document().diagram_name, "X");
    memory.fail_writes(Some(StorageFailure::Unavailable));
    rig.editor.delete_diagram("d1");
    assert_eq!(rig.editor.storage_status(), StorageStatus::Unavailable);
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d1"));
    assert_eq!(memory.load_index().len(), 1);
}

#[test]
fn a_status_has_the_status_of_its_failure() {
    assert_eq!(
        StorageStatus::from(StorageFailure::Full),
        StorageStatus::Full
    );
    assert_eq!(
        StorageStatus::from(StorageFailure::Unavailable),
        StorageStatus::Unavailable
    );
    assert_eq!(StorageStatus::default(), StorageStatus::Ok);
}
