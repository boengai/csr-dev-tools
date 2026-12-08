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

/// No React case: `main` drops the edit.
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
