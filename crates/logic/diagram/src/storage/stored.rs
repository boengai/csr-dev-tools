use serde_json::Value;

use super::store::{Read, Store};
use super::{BACKUP_KEY, DiagramStorage, STORAGE_KEY};
use crate::restore::restore_schema;
use crate::schema::{DiagramIndexEntry, DiagramSchema, StorageFailure};

/// Where the text of the store lives: `localStorage`, behind an adapter.
pub trait TextStore {
    /// The text under `key`. `Ok(None)` only when there is none; an `Err` is
    /// storage that cannot be read.
    fn get(&self, key: &str) -> Result<Option<String>, StorageFailure>;
    /// Saves `text` under `key`. `StorageFailure::Full` is a quota error.
    fn set(&self, key: &str, text: &str) -> Result<(), StorageFailure>;
}

/// The diagrams in one value of a [`TextStore`], as `main` keeps them.
pub struct StoredDiagrams<T: TextStore> {
    text: T,
    new_id: Box<dyn Fn() -> String>,
}

impl<T: TextStore> StoredDiagrams<T> {
    /// `new_id` gives a new diagram its id (see [`crate::diagram_id`]).
    pub fn new(text: T, new_id: impl Fn() -> String + 'static) -> Self {
        Self {
            text,
            new_id: Box::new(new_id),
        }
    }

    /// Storage that cannot be read is `Unavailable`, whatever it says.
    fn read(&self) -> Result<Read, StorageFailure> {
        match self.text.get(STORAGE_KEY) {
            Ok(Some(raw)) => Ok(Store::read(&raw)),
            Ok(None) => Ok(Read::Store(Store::empty())),
            Err(_) => Err(StorageFailure::Unavailable),
        }
    }

    /// Reads never fail: what cannot be read looks empty.
    fn read_or_empty(&self) -> Store {
        match self.read() {
            Ok(Read::Store(store)) => store,
            Ok(Read::Corrupt(_) | Read::Unsupported) | Err(_) => Store::empty(),
        }
    }

    /// The one read-modify-write path of every change. If the read fails, so
    /// does the write: storage that is blocked must never be replaced with an
    /// empty store. A store that is not one is copied to `BACKUP_KEY` first,
    /// unless a copy is there already.
    fn update<R>(&self, change: impl FnOnce(&mut Store) -> R) -> Result<R, StorageFailure> {
        let mut store = match self.read()? {
            Read::Store(store) => store,
            Read::Unsupported => return Err(StorageFailure::Unavailable),
            Read::Corrupt(raw) => {
                let backed_up = self
                    .text
                    .get(BACKUP_KEY)
                    .map_err(|_| StorageFailure::Unavailable)?;
                if backed_up.is_none() {
                    self.text.set(BACKUP_KEY, &raw)?;
                }
                Store::empty()
            }
        };
        let out = change(&mut store);
        let text = store.to_text();
        // A value nested so deep that the next read refuses it would hide every diagram.
        if !matches!(Store::read(&text), Read::Store(_)) {
            return Err(StorageFailure::Unavailable);
        }
        self.text.set(STORAGE_KEY, &text)?;
        Ok(out)
    }
}

impl<T: TextStore> DiagramStorage for StoredDiagrams<T> {
    fn load_index(&self) -> Vec<DiagramIndexEntry> {
        self.read_or_empty().index
    }

    fn save_index(&self, index: &[DiagramIndexEntry]) -> Result<(), StorageFailure> {
        self.update(|store| store.index = index.to_vec())
    }

    fn load_diagram(&self, id: &str) -> Option<DiagramSchema> {
        let store = self.read_or_empty();
        Some(restore_schema(store.diagrams.get(id)?.as_object()?))
    }

    fn save_diagram(&self, id: &str, schema: &DiagramSchema) -> Result<(), StorageFailure> {
        let value = serde_json::to_value(schema).unwrap_or(Value::Null);
        self.update(|store| {
            store.diagrams.insert(id.to_owned(), value);
        })
    }

    fn save_diagram_with_index(
        &self,
        id: &str,
        schema: &DiagramSchema,
        entry: &dyn Fn(Option<&DiagramIndexEntry>) -> DiagramIndexEntry,
    ) -> Result<Vec<DiagramIndexEntry>, StorageFailure> {
        let value = serde_json::to_value(schema).unwrap_or(Value::Null);
        self.update(|store| {
            store.diagrams.insert(id.to_owned(), value);
            let at = store.index.iter().position(|e| e.id == id);
            let next = entry(at.and_then(|at| store.index.get(at)));
            match at.and_then(|at| store.index.get_mut(at)) {
                Some(slot) => *slot = next,
                None => store.index.push(next),
            }
            store.index.clone()
        })
    }

    fn delete_diagram(&self, id: &str) -> Result<(), StorageFailure> {
        self.update(|store| {
            store.diagrams.shift_remove(id);
            store.index.retain(|entry| entry.id != id);
        })
    }

    fn generate_id(&self) -> String {
        (self.new_id)()
    }
}
