use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use super::{DiagramStorage, TextStore};
use crate::schema::{DiagramIndexEntry, DiagramSchema, StorageFailure};

/// The saved diagrams in memory (`createInMemoryDiagramStorage`), counting
/// what is saved and deleted. A failure can be set, and then each write
/// fails with it.
#[derive(Default)]
pub struct MemoryStorage {
    diagrams: RefCell<BTreeMap<String, DiagramSchema>>,
    index: RefCell<Vec<DiagramIndexEntry>>,
    saves: Cell<usize>,
    deletes: Cell<usize>,
    ids: Cell<usize>,
    failure: Cell<Option<StorageFailure>>,
}

impl MemoryStorage {
    /// Times a diagram was saved, by `save_diagram` or with its index entry.
    pub fn saves(&self) -> usize {
        self.saves.get()
    }

    pub fn deletes(&self) -> usize {
        self.deletes.get()
    }

    /// Makes every write fail with `failure`, or none with `None`.
    pub fn fail_writes(&self, failure: Option<StorageFailure>) {
        self.failure.set(failure);
    }

    fn writable(&self) -> Result<(), StorageFailure> {
        self.failure.get().map_or(Ok(()), Err)
    }
}

impl DiagramStorage for MemoryStorage {
    fn load_index(&self) -> Vec<DiagramIndexEntry> {
        self.index.borrow().clone()
    }

    fn save_index(&self, index: &[DiagramIndexEntry]) -> Result<(), StorageFailure> {
        self.writable()?;
        *self.index.borrow_mut() = index.to_vec();
        Ok(())
    }

    fn load_diagram(&self, id: &str) -> Option<DiagramSchema> {
        self.diagrams.borrow().get(id).cloned()
    }

    fn save_diagram(&self, id: &str, schema: &DiagramSchema) -> Result<(), StorageFailure> {
        self.writable()?;
        self.diagrams
            .borrow_mut()
            .insert(id.to_owned(), schema.clone());
        self.saves.set(self.saves.get() + 1);
        Ok(())
    }

    fn save_diagram_with_index(
        &self,
        id: &str,
        schema: &DiagramSchema,
        entry: &dyn Fn(Option<&DiagramIndexEntry>) -> DiagramIndexEntry,
    ) -> Result<Vec<DiagramIndexEntry>, StorageFailure> {
        self.save_diagram(id, schema)?;
        let mut index = self.index.borrow_mut();
        let at = index.iter().position(|e| e.id == id);
        let next = entry(at.and_then(|at| index.get(at)));
        match at.and_then(|at| index.get_mut(at)) {
            Some(slot) => *slot = next,
            None => index.push(next),
        }
        Ok(index.clone())
    }

    fn delete_diagram(&self, id: &str) -> Result<(), StorageFailure> {
        self.writable()?;
        self.diagrams.borrow_mut().remove(id);
        self.index.borrow_mut().retain(|entry| entry.id != id);
        self.deletes.set(self.deletes.get() + 1);
        Ok(())
    }

    fn generate_id(&self) -> String {
        self.ids.set(self.ids.get() + 1);
        format!("id-{}", self.ids.get())
    }
}

/// A [`TextStore`] in memory, counting what is read and written, that can be
/// made to fail.
#[derive(Default)]
pub struct MemoryTextStore {
    items: RefCell<BTreeMap<String, String>>,
    reads: Cell<usize>,
    writes: Cell<usize>,
    unreadable: Cell<bool>,
    write_failure: Cell<Option<StorageFailure>>,
}

impl MemoryTextStore {
    pub fn with(entries: &[(&str, &str)]) -> Self {
        let store = Self::default();
        store.items.replace(
            entries
                .iter()
                .map(|(key, text)| ((*key).to_owned(), (*text).to_owned()))
                .collect(),
        );
        store
    }

    pub fn text(&self, key: &str) -> Option<String> {
        self.items.borrow().get(key).cloned()
    }

    /// Every key and its text.
    pub fn snapshot(&self) -> BTreeMap<String, String> {
        self.items.borrow().clone()
    }

    pub fn reads(&self) -> usize {
        self.reads.get()
    }

    pub fn writes(&self) -> usize {
        self.writes.get()
    }

    /// Makes every read fail, as storage that is blocked does.
    pub fn block_reads(&self, blocked: bool) {
        self.unreadable.set(blocked);
    }

    /// Makes every write fail with `failure`, or none with `None`.
    pub fn fail_writes(&self, failure: Option<StorageFailure>) {
        self.write_failure.set(failure);
    }
}

impl TextStore for MemoryTextStore {
    fn get(&self, key: &str) -> Result<Option<String>, StorageFailure> {
        self.reads.set(self.reads.get() + 1);
        if self.unreadable.get() {
            return Err(StorageFailure::Unavailable);
        }
        Ok(self.text(key))
    }

    fn set(&self, key: &str, text: &str) -> Result<(), StorageFailure> {
        self.writes.set(self.writes.get() + 1);
        self.write_failure.get().map_or(Ok(()), Err)?;
        self.items
            .borrow_mut()
            .insert(key.to_owned(), text.to_owned());
        Ok(())
    }
}

impl<T: TextStore + ?Sized> TextStore for std::rc::Rc<T> {
    fn get(&self, key: &str) -> Result<Option<String>, StorageFailure> {
        (**self).get(key)
    }

    fn set(&self, key: &str, text: &str) -> Result<(), StorageFailure> {
        (**self).set(key, text)
    }
}
