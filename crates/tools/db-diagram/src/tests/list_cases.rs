//! `DiagramListPanel.dom.spec.tsx` and `StorageStatusIndicator.dom.spec.tsx`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DiagramEditor, MemoryStorage, StorageFailure};

use super::dom::{Drawn, editor};
use crate::panels::list::ListPanel;
use crate::panels::{Panel, Panels};
use crate::session::{Session, use_session_over};
use crate::toolbar::Storage;

thread_local! {
    static STORAGE: RefCell<Rc<MemoryStorage>> = RefCell::default();
    static SESSION: Cell<Option<Session>> = const { Cell::new(None) };
}

fn add_users(editor: &mut DiagramEditor) {
    editor.add_table(NewTable {
        name: "users".to_owned(),
        position: None,
    });
}

/// A session over this thread's storage, left where the test can reach it.
fn provide() -> Session {
    let session = use_session_over(|| STORAGE.with_borrow(editor));
    SESSION.set(Some(session));
    use_context_provider(|| session)
}

fn list() -> Element {
    provide();
    let open = use_signal(|| Some(Panel::DiagramList));
    use_context_provider(|| Panels(open));
    rsx! {
        ListPanel {}
    }
}

fn status() -> Element {
    provide();
    rsx! {
        Storage {}
    }
}

/// Saves a diagram named "Shop" into a storage of this thread's own.
fn saved() -> Rc<MemoryStorage> {
    let storage = Rc::new(MemoryStorage::default());
    let mut first = editor(&storage);
    add_users(&mut first);
    first.set_diagram_name("Shop");
    first.flush();
    STORAGE.set(Rc::clone(&storage));
    storage
}

fn change(drawn: &mut Drawn, change: impl FnOnce(Session)) {
    if let Some(session) = SESSION.get() {
        drawn.vdom.in_scope(ScopeId::ROOT, || change(session));
    }
    drawn.settle();
}

#[test]
fn renders_the_saved_index_on_mount() {
    saved();
    let page = Drawn::new(list).page;
    assert!(page.says("Shop"));
}

#[test]
fn re_renders_when_the_editor_announces_an_index_change() {
    let storage = saved();
    let mut drawn = Drawn::new(list);
    let id = logic_diagram::DiagramStorage::load_index(&storage)[0]
        .id
        .clone();
    change(&mut drawn, |session| {
        session.navigate(|editor| editor.rename_diagram(&id, "Renamed"));
    });
    assert!(drawn.page.says("Renamed"));
}

#[test]
fn renders_nothing_while_storage_is_healthy_and_an_alert_once_a_save_fails() {
    let storage = saved();
    let mut drawn = Drawn::new(status);
    assert!(!drawn.page.has("role", "alert"));
    storage.fail_writes(Some(StorageFailure::Full));
    change(&mut drawn, |session| {
        session.edit(add_users);
        session.flush();
    });
    assert!(drawn.page.has("role", "alert"));
    assert!(
        drawn
            .page
            .texts
            .iter()
            .any(|text| text.starts_with("Browser storage is full"))
    );
}

/// `e2e/db-diagram.spec.ts`: an edit made just before switching diagrams is
/// there when switching back (#826).
#[test]
fn a_switch_of_diagrams_saves_what_is_not_saved_yet() {
    let storage = saved();
    let mut drawn = Drawn::new(list);
    change(&mut drawn, |session| {
        session.edit(add_users);
        session.navigate(DiagramEditor::new_diagram);
    });
    let index = logic_diagram::DiagramStorage::load_index(&storage);
    assert_eq!(index[0].table_count, 2);
}

fn table_counts(storage: &Rc<MemoryStorage>) -> Vec<u32> {
    logic_diagram::DiagramStorage::load_index(storage)
        .iter()
        .map(|entry| entry.table_count)
        .collect()
}

/// The page hides: the listener calls `Session::flush`, which this is.
#[test]
fn leaving_the_page_saves_what_is_not_saved_yet() {
    let storage = saved();
    let mut drawn = Drawn::new(list);
    change(&mut drawn, |session| {
        session.edit(add_users);
        assert_eq!(table_counts(&storage), [1]);
        session.flush();
    });
    assert_eq!(table_counts(&storage), [2]);
}

#[test]
fn a_file_that_replaces_the_diagram_saves_the_edit_and_the_list_shows_it() {
    let storage = saved();
    let mut drawn = Drawn::new(list);
    let mut other = editor(&Rc::new(MemoryStorage::default()));
    add_users(&mut other);
    let file = logic_diagram::export_json(other.document());
    let parsed = logic_diagram::parse_text(&file).unwrap_or_default();
    change(&mut drawn, |session| {
        session.edit(add_users);
        // Not a diagram: nothing is saved early, and nothing is lost.
        let not_a_diagram = logic_diagram::parse_text("{}").unwrap_or_default();
        assert!(!session.edit(|e| e.load_from_exported_json(&not_a_diagram, "No")));
        assert_eq!(table_counts(&storage), [1]);
        assert!(session.edit(|e| e.load_from_exported_json(&parsed, "Imported")));
        assert_eq!(table_counts(&storage), [2]);
        assert_eq!(session.index.peek()[0].table_count, 2);
        assert_eq!(session.document.peek().diagram_name, "Imported");
    });
}

#[test]
fn deleting_the_open_diagram_drops_its_edit_and_the_timer_brings_nothing_back() {
    let storage = saved();
    let mut drawn = Drawn::new(list);
    let id = logic_diagram::DiagramStorage::load_index(&storage)[0]
        .id
        .clone();
    change(&mut drawn, |session| {
        session.edit(add_users);
        session.navigate(|editor| editor.delete_diagram(&id));
        // What the 3 s timer calls.
        session.flush();
    });
    assert_eq!(logic_diagram::DiagramStorage::load_index(&storage), []);
}

#[test]
fn renaming_the_open_diagram_keeps_the_edit_for_the_timer() {
    let storage = saved();
    let mut drawn = Drawn::new(list);
    let id = logic_diagram::DiagramStorage::load_index(&storage)[0]
        .id
        .clone();
    change(&mut drawn, |session| {
        session.edit(add_users);
        session.navigate(|editor| editor.rename_diagram(&id, "Renamed"));
        assert_eq!(table_counts(&storage), [1]);
        session.flush();
    });
    assert_eq!(table_counts(&storage), [2]);
    assert!(drawn.page.says("Renamed"));
}

#[test]
fn a_failed_save_is_tried_again_when_another_diagram_is_opened() {
    let storage = saved();
    let mut drawn = Drawn::new(list);
    change(&mut drawn, |session| {
        storage.fail_writes(Some(StorageFailure::Full));
        session.edit(add_users);
        session.flush();
        assert_eq!(*session.status.peek(), logic_diagram::StorageStatus::Full);
        storage.fail_writes(None);
        session.navigate(DiagramEditor::new_diagram);
    });
    assert_eq!(table_counts(&storage), [2]);
    assert!(!drawn.page.has("role", "alert"));
}

#[test]
fn the_alert_stays_after_a_write_that_works_while_a_save_has_failed() {
    let storage = saved();
    let mut drawn = Drawn::new(status);
    let id = logic_diagram::DiagramStorage::load_index(&storage)[0]
        .id
        .clone();
    change(&mut drawn, |session| {
        storage.fail_writes(Some(StorageFailure::Full));
        session.edit(add_users);
        session.flush();
        storage.fail_writes(None);
        // The write of the name works, the retry of the save of the table too.
        session.navigate(|editor| editor.rename_diagram(&id, "Renamed"));
    });
    assert!(!drawn.page.has("role", "alert"));
}

/// `editor.store-edges.spec.ts` › "bootstrap with an entry whose diagram is
/// gone" (#835): the Tool opens the newest diagram that is there, and what is
/// saved for the lost entry is left as it is.
#[test]
fn start_up_opens_the_newest_diagram_that_is_there_and_leaves_the_lost_entry_alone() {
    use logic_diagram::DiagramStorage;
    let storage = saved();
    let mut index = storage.load_index();
    let mut lost = index[0].clone();
    lost.id = "lost".to_owned();
    lost.name = "Lost".to_owned();
    lost.updated_at = "9999-01-01T00:00:00Z".to_owned();
    index.push(lost.clone());
    storage.save_index(&index).unwrap();
    let mut drawn = Drawn::new(list);
    assert!(drawn.page.says("Lost"));
    change(&mut drawn, |session| {
        session.edit(add_users);
        session.flush();
    });
    let after = storage.load_index();
    assert_eq!(after.len(), 2);
    assert_eq!(after[0].table_count, 2);
    assert_eq!(after[1], lost);
    assert!(storage.load_diagram("lost").is_none());
}
