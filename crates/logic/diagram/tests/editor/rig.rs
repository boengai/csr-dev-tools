//! An editor over storage the spec can look into.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use logic_diagram::{
    ColumnConstraint, ColumnType, DiagramEditor, DiagramIndexEntry, DiagramSchema, DiagramStorage,
    EditorParts, Extra, Position, SchemaTable, SequentialMinters, TableColumn,
};

use crate::fake_codecs::FakeCodecs;

pub(crate) struct Rig {
    pub(crate) editor: DiagramEditor,
    /// The time the editor's clock tells.
    pub(crate) now: Rc<RefCell<String>>,
}

/// A rig over a `MemoryStorage`, which is also given back.
pub(crate) fn rig() -> (Rig, Rc<logic_diagram::MemoryStorage>) {
    let memory = Rc::new(logic_diagram::MemoryStorage::default());
    let now = Rc::new(RefCell::new("2026-05-14T00:00:00Z".to_owned()));
    let clock = Rc::clone(&now);
    let parts = EditorParts {
        storage: Box::new(Rc::clone(&memory)),
        codecs: Box::new(FakeCodecs),
        minters: Box::new(SequentialMinters::default()),
        clock: Box::new(move || clock.borrow().clone()),
    };
    (
        Rig {
            editor: DiagramEditor::new(parts),
            now,
        },
        memory,
    )
}

/// How many times something happened, counted by a listener.
pub(crate) fn counter() -> (Rc<Cell<usize>>, impl Fn() + 'static) {
    let count = Rc::new(Cell::new(0));
    let inner = Rc::clone(&count);
    (count, move || inner.set(inner.get() + 1))
}

pub(crate) fn entry(id: &str, name: &str, updated_at: &str) -> DiagramIndexEntry {
    DiagramIndexEntry {
        created_at: String::new(),
        id: id.to_owned(),
        name: name.to_owned(),
        table_count: 1,
        updated_at: updated_at.to_owned(),
        extra: Extra::new(),
    }
}

pub(crate) fn users_schema() -> DiagramSchema {
    let id = TableColumn {
        constraints: ColumnConstraint {
            is_nullable: false,
            is_primary_key: true,
            is_unique: true,
            ..ColumnConstraint::default()
        },
        id: "c1".into(),
        name: "id".into(),
        column_type: ColumnType::Uuid,
        extra: Extra::new(),
    };
    DiagramSchema {
        tables: vec![SchemaTable {
            id: "t1".into(),
            name: "users".into(),
            columns: vec![id],
            position: Position::default(),
        }],
        relationships: vec![],
    }
}

/// Saved diagrams `d1`, and `d2` if asked, each of `users_schema`, listed
/// under the names given.
pub(crate) fn saved(storage: &logic_diagram::MemoryStorage, diagrams: &[(&str, &str, &str)]) {
    let mut index = Vec::new();
    for (id, name, updated_at) in diagrams {
        storage.save_diagram(id, &users_schema()).unwrap();
        index.push(entry(id, name, updated_at));
    }
    storage.save_index(&index).unwrap();
}
