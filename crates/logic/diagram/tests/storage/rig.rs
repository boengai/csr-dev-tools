//! A store in memory, written and read through `StoredDiagrams`.

use std::rc::Rc;

use logic_diagram::{
    BACKUP_KEY, ColumnConstraint, ColumnType, DiagramIndexEntry, DiagramSchema, Extra,
    MemoryTextStore, Position, STORAGE_KEY, SchemaTable, StoredDiagrams, TableColumn,
};
use serde_json::Value;

pub(crate) struct Rig {
    pub(crate) text: Rc<MemoryTextStore>,
    pub(crate) storage: StoredDiagrams<Rc<MemoryTextStore>>,
}

pub(crate) fn rig_with(entries: &[(&str, &str)]) -> Rig {
    let text = Rc::new(MemoryTextStore::with(entries));
    let storage = StoredDiagrams::new(text.clone(), || "generated".to_owned());
    Rig { text, storage }
}

pub(crate) fn rig_seeded(store: &Value) -> Rig {
    rig_with(&[(STORAGE_KEY, &store.to_string())])
}

impl Rig {
    /// The store as it is saved now.
    pub(crate) fn stored(&self) -> Value {
        serde_json::from_str(&self.text.text(STORAGE_KEY).unwrap_or_default()).unwrap_or_default()
    }

    pub(crate) fn backup(&self) -> Option<String> {
        self.text.text(BACKUP_KEY)
    }
}

pub(crate) fn sample_schema() -> DiagramSchema {
    DiagramSchema {
        relationships: vec![],
        tables: vec![SchemaTable {
            id: "t1".into(),
            name: "users".into(),
            columns: vec![TableColumn {
                constraints: ColumnConstraint {
                    is_primary_key: true,
                    is_unique: true,
                    ..ColumnConstraint::default()
                },
                id: "c1".into(),
                name: "id".into(),
                column_type: ColumnType::Serial,
                extra: Extra::new(),
            }],
            position: Position::default(),
            extra: Extra::new(),
        }],
    }
}

pub(crate) fn sample_entry() -> DiagramIndexEntry {
    DiagramIndexEntry {
        created_at: "2026-02-25T00:00:00.000Z".into(),
        id: "diagram-1".into(),
        name: "My Diagram".into(),
        table_count: 2,
        updated_at: "2026-02-25T01:00:00.000Z".into(),
        extra: Extra::new(),
    }
}
