//! An editor over storage the spec can look into.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use logic_diagram::{
    ColumnConstraint, ColumnType, DiagramCodecs, DiagramEditor, DiagramIndexEntry, DiagramSchema,
    DiagramStorage, EditorParts, Extra, MemoryTextStore, Position, STORAGE_KEY, SchemaTable,
    SequentialMinters, StorageFailure, StoredDiagrams, TableColumn,
};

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
        codecs: Box::new(DiagramCodecs),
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
            extra: Extra::new(),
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

/// Storage whose saves of a diagram can fail, and are counted, while a
/// rename or a delete still works, as when a diagram is too big for what is left.
pub(crate) struct Flaky {
    inner: Rc<logic_diagram::MemoryStorage>,
    failing: Cell<Option<StorageFailure>>,
    attempts: Cell<usize>,
}

impl Flaky {
    pub(crate) fn fail_saves(&self, failure: Option<StorageFailure>) {
        self.failing.set(failure);
    }

    /// Saves asked for, whether they worked or not.
    pub(crate) fn attempts(&self) -> usize {
        self.attempts.get()
    }
}

impl DiagramStorage for Flaky {
    fn load_index(&self) -> Vec<DiagramIndexEntry> {
        self.inner.load_index()
    }
    fn save_index(&self, index: &[DiagramIndexEntry]) -> Result<(), StorageFailure> {
        self.inner.save_index(index)
    }
    fn load_diagram(&self, id: &str) -> Option<DiagramSchema> {
        self.inner.load_diagram(id)
    }
    fn save_diagram(&self, id: &str, schema: &DiagramSchema) -> Result<(), StorageFailure> {
        self.inner.save_diagram(id, schema)
    }
    fn save_diagram_with_index(
        &self,
        id: &str,
        schema: &DiagramSchema,
        entry: &dyn Fn(Option<&DiagramIndexEntry>) -> DiagramIndexEntry,
    ) -> Result<Vec<DiagramIndexEntry>, StorageFailure> {
        self.attempts.set(self.attempts.get() + 1);
        self.failing.get().map_or(Ok(()), Err)?;
        self.inner.save_diagram_with_index(id, schema, entry)
    }
    fn delete_diagram(&self, id: &str) -> Result<(), StorageFailure> {
        self.inner.delete_diagram(id)
    }
    fn generate_id(&self) -> String {
        self.inner.generate_id()
    }
}

/// A rig over a [`Flaky`] storage, with `d1` "One" and `d2` "Two" saved.
pub(crate) fn flaky_rig() -> (Rig, Rc<Flaky>, Rc<logic_diagram::MemoryStorage>) {
    let (mut rig, memory) = rig();
    saved(
        &memory,
        &[
            ("d1", "One", "2026-05-02T00:00:00Z"),
            ("d2", "Two", "2026-05-02T00:00:00Z"),
        ],
    );
    let flaky = Rc::new(Flaky {
        inner: Rc::clone(&memory),
        failing: Cell::new(None),
        attempts: Cell::new(0),
    });
    let now = Rc::clone(&rig.now);
    rig.editor = DiagramEditor::new(EditorParts {
        storage: Box::new(Rc::clone(&flaky)),
        codecs: Box::new(DiagramCodecs),
        minters: Box::new(SequentialMinters::default()),
        clock: Box::new(move || now.borrow().clone()),
    });
    (rig, flaky, memory)
}

/// An editor over the store `seed` is, as `localStorage` holds it, and the text
/// store to look at what it wrote.
pub(crate) fn stored_rig(seed: &serde_json::Value) -> (Rig, Rc<MemoryTextStore>) {
    let text = Rc::new(MemoryTextStore::with(&[(STORAGE_KEY, &seed.to_string())]));
    let (mut rig, _) = rig();
    let now = Rc::clone(&rig.now);
    rig.editor = DiagramEditor::new(EditorParts {
        storage: Box::new(StoredDiagrams::new(Rc::clone(&text), || {
            "minted".to_owned()
        })),
        codecs: Box::new(DiagramCodecs),
        minters: Box::new(SequentialMinters::default()),
        clock: Box::new(move || now.borrow().clone()),
    });
    (rig, text)
}

/// The store as the editor left it.
pub(crate) fn stored_value(text: &MemoryTextStore) -> serde_json::Value {
    serde_json::from_str(&text.text(STORAGE_KEY).unwrap_or_default()).unwrap_or_default()
}
