//! `editor.persistence.spec.ts` › "`DiagramEditor` keeps a pending edit across
//! lifecycle calls" (#826). The timer is the caller's, so where the spec
//! advanced a fake clock these call `flush`.

use std::cell::RefCell;
use std::rc::Rc;

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DiagramDocument, DiagramStorage};
use serde_json::json;

use crate::rig::{Rig, entry, rig, saved, users_schema};

fn seeded() -> (Rig, Rc<logic_diagram::MemoryStorage>) {
    let (rig, memory) = rig();
    saved(
        &memory,
        &[
            ("d1", "One", "2026-05-02T00:00:00Z"),
            ("d2", "Two", "2026-05-02T00:00:00Z"),
        ],
    );
    (rig, memory)
}

fn orders() -> NewTable {
    NewTable {
        name: "orders".into(),
        position: None,
    }
}

fn tables_of(memory: &logic_diagram::MemoryStorage, id: &str) -> Option<usize> {
    memory.load_diagram(id).map(|schema| schema.tables.len())
}

fn ids(memory: &logic_diagram::MemoryStorage) -> Vec<String> {
    memory.load_index().into_iter().map(|e| e.id).collect()
}

/// An exported diagram, as `load_from_exported_json` is given one.
fn exported() -> serde_json::Value {
    serde_json::to_value(users_schema()).unwrap()
}

#[test]
fn load_saves_the_edit_of_the_diagram_it_leaves() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.load_diagram("d2");
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d2"));
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(tables_of(&memory, "d2"), Some(1));
    // Nothing is left for the timer to save.
    assert!(!rig.editor.autosave_pending());
    let saves = memory.saves();
    rig.editor.flush();
    assert_eq!(memory.saves(), saves);
}

#[test]
fn loading_the_open_diagram_keeps_the_pending_edit_and_shows_no_older_copy() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.load_diagram("d1");
    assert_eq!(rig.editor.document().table_order.len(), 2);
    assert_eq!(tables_of(&memory, "d1"), Some(2));
}

#[test]
fn new_saves_the_edit_first_and_names_the_next_diagram_after_it() {
    let (mut rig, memory) = seeded();
    rig.editor.new_diagram();
    rig.editor.add_table(orders());
    rig.editor.new_diagram();
    assert_eq!(ids(&memory), ["d1", "d2", "id-1"]);
    assert_eq!(tables_of(&memory, "id-1"), Some(1));
    assert_eq!(rig.editor.document().diagram_id, None);
    assert_eq!(rig.editor.document().table_order, Vec::<String>::new());
    // "Untitled Diagram" now belongs to the saved diagram.
    assert_eq!(rig.editor.document().diagram_name, "Untitled Diagram 2");
    rig.editor.flush();
    assert_eq!(memory.load_index().len(), 3);
}

#[test]
fn new_does_not_save_an_untouched_empty_diagram() {
    let (mut rig, memory) = seeded();
    let saves = memory.saves();
    rig.editor.new_diagram();
    rig.editor.new_diagram();
    assert_eq!(memory.saves(), saves);
    assert_eq!(memory.load_index().len(), 2);
}

#[test]
fn deleting_another_diagram_saves_the_pending_edit() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.delete_diagram("d2");
    assert_eq!(memory.load_diagram("d2"), None);
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn deleting_the_open_diagram_drops_its_edit_instead_of_writing_it_back() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.delete_diagram("d1");
    assert!(!rig.editor.autosave_pending());
    rig.editor.flush();
    assert_eq!(memory.load_diagram("d1"), None);
    assert_eq!(ids(&memory), ["d2"]);
    assert_eq!(rig.editor.document().diagram_id, None);
}

#[test]
fn renaming_the_open_diagram_keeps_both_the_pending_edit_and_the_new_name() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.rename_diagram("d1", "Renamed");
    assert_eq!(rig.editor.document().table_order.len(), 2);
    assert!(rig.editor.autosave_pending());
    rig.editor.flush();
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(memory.load_index()[0].name, "Renamed");
    assert_eq!(rig.editor.document().diagram_name, "Renamed");
}

#[test]
fn renaming_another_diagram_leaves_the_pending_edit_and_its_later_save_alone() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.rename_diagram("d2", "Renamed");
    rig.editor.flush();
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    let names: Vec<_> = memory.load_index().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["One", "Renamed"]);
}

#[test]
fn replacing_the_document_saves_the_edit_of_the_one_it_replaces() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.replace_document(DiagramDocument {
        diagram_name: "Other".into(),
        ..DiagramDocument::default()
    });
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(rig.editor.document().diagram_name, "Other");
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn a_json_import_saves_the_edit_it_replaces_then_is_saved_as_a_new_diagram() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    assert!(rig.editor.load_from_exported_json(&exported(), "Imported"));
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(rig.editor.document().diagram_id, None);
    assert_eq!(rig.editor.document().diagram_name, "Imported");
    assert!(rig.editor.autosave_pending());
    rig.editor.flush();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("id-1"));
    assert_eq!(tables_of(&memory, "d1"), Some(2));
}

#[test]
fn an_invalid_json_import_saves_nothing_early_and_loses_nothing() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    assert!(
        !rig.editor
            .load_from_exported_json(&json!({ "garbage": true }), "X")
    );
    assert_eq!(tables_of(&memory, "d1"), Some(1));
    rig.editor.flush();
    assert_eq!(tables_of(&memory, "d1"), Some(2));
}

#[test]
fn calls_that_do_nothing_leave_the_pending_edit_to_its_timer() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.add_table(orders());
    rig.editor.load_diagram("missing");
    rig.editor.rename_diagram("missing", "X");
    rig.editor.rename_diagram("d1", "   ");
    assert_eq!(rig.editor.document().table_order.len(), 2);
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("d1"));
    assert!(rig.editor.autosave_pending());
    assert_eq!(tables_of(&memory, "d1"), Some(1));
    rig.editor.flush();
    assert_eq!(tables_of(&memory, "d1"), Some(2));
    assert_eq!(memory.load_index()[0].name, "One");
}

#[test]
fn a_diagram_without_a_pending_edit_keeps_its_updated_at() {
    let (mut rig, memory) = seeded();
    rig.editor.load_diagram("d1");
    rig.editor.load_diagram("d2");
    rig.editor.new_diagram();
    rig.editor.flush();
    rig.editor.delete_diagram("d1");
    assert_eq!(
        memory.load_index(),
        [entry("d2", "Two", "2026-05-02T00:00:00Z")]
    );
}

#[test]
fn listeners_hear_the_saved_index_before_the_new_document_and_the_document_once() {
    let (mut rig, memory) = seeded();
    rig.editor.new_diagram();
    rig.editor.add_table(orders());
    let events = Rc::new(RefCell::new(Vec::<String>::new()));
    let sink = Rc::clone(&events);
    rig.editor.subscribe_to_index(move |index| {
        let ids: Vec<_> = index.iter().map(|e| e.id.as_str()).collect();
        sink.borrow_mut().push(format!("index:{}", ids.join(",")));
    });
    let sink = Rc::clone(&events);
    rig.editor.subscribe(move |document| {
        let id = document.diagram_id.as_deref().unwrap_or("none");
        let count = document.table_order.len();
        sink.borrow_mut().push(format!("document:{id}:{count}"));
    });
    rig.editor.load_diagram("d2");
    assert_eq!(*events.borrow(), ["index:d1,d2,id-1", "document:d2:1"]);
    assert_eq!(memory.load_index().len(), 3);
}

#[test]
fn flush_hears_the_index_first_and_then_the_id_it_made() {
    let (mut rig, _) = seeded();
    rig.editor.new_diagram();
    rig.editor.add_table(orders());
    let events = Rc::new(RefCell::new(Vec::<&str>::new()));
    let sink = Rc::clone(&events);
    rig.editor
        .subscribe_to_index(move |_| sink.borrow_mut().push("index"));
    let sink = Rc::clone(&events);
    rig.editor
        .subscribe(move |_| sink.borrow_mut().push("document"));
    rig.editor.flush();
    assert_eq!(*events.borrow(), ["index", "document"]);
}
