//! Where diagrams are saved: the `DiagramStorage` the editor works through,
//! the store in one `localStorage` value that implements it, and a copy held in
//! memory for tests (`src/diagram/storage.ts` and `codecs/storage.ts`).
//!
//! Only the text store under it touches the browser, and it is a thin adapter
//! in `persist` (ADR-0032 decision 5).

mod memory;
mod store;
mod stored;

pub use memory::{MemoryStorage, MemoryTextStore};
pub use stored::{StoredDiagrams, TextStore};

use crate::schema::{DiagramIndexEntry, DiagramSchema, StorageFailure};

/// The key the diagrams are saved under: the index and every diagram, in one
/// value.
pub const STORAGE_KEY: &str = "csr-dev-tools-db-diagrams";
/// An unreadable store is copied here once, before the first write replaces it,
/// so a corrupted value is never destroyed without a trace.
pub const BACKUP_KEY: &str = "csr-dev-tools-db-diagrams-corrupt-backup";

/// The saved diagrams. A read never fails: storage that is blocked or holds
/// nothing readable looks empty. A write fails with why, and never replaces
/// what it could not read first.
pub trait DiagramStorage {
    fn load_index(&self) -> Vec<DiagramIndexEntry>;
    fn save_index(&self, index: &[DiagramIndexEntry]) -> Result<(), StorageFailure>;
    fn load_diagram(&self, id: &str) -> Option<DiagramSchema>;
    fn save_diagram(&self, id: &str, schema: &DiagramSchema) -> Result<(), StorageFailure>;
    /// One read and one write that store the schema and put its index entry in
    /// the list together. `entry` is given the entry the diagram had, if any.
    /// It gives back the new index.
    fn save_diagram_with_index(
        &self,
        id: &str,
        schema: &DiagramSchema,
        entry: &dyn Fn(Option<&DiagramIndexEntry>) -> DiagramIndexEntry,
    ) -> Result<Vec<DiagramIndexEntry>, StorageFailure>;
    fn delete_diagram(&self, id: &str) -> Result<(), StorageFailure>;
    fn generate_id(&self) -> String;
}

impl<T: DiagramStorage + ?Sized> DiagramStorage for std::rc::Rc<T> {
    fn load_index(&self) -> Vec<DiagramIndexEntry> {
        (**self).load_index()
    }
    fn save_index(&self, index: &[DiagramIndexEntry]) -> Result<(), StorageFailure> {
        (**self).save_index(index)
    }
    fn load_diagram(&self, id: &str) -> Option<DiagramSchema> {
        (**self).load_diagram(id)
    }
    fn save_diagram(&self, id: &str, schema: &DiagramSchema) -> Result<(), StorageFailure> {
        (**self).save_diagram(id, schema)
    }
    fn save_diagram_with_index(
        &self,
        id: &str,
        schema: &DiagramSchema,
        entry: &dyn Fn(Option<&DiagramIndexEntry>) -> DiagramIndexEntry,
    ) -> Result<Vec<DiagramIndexEntry>, StorageFailure> {
        (**self).save_diagram_with_index(id, schema, entry)
    }
    fn delete_diagram(&self, id: &str) -> Result<(), StorageFailure> {
        (**self).delete_diagram(id)
    }
    fn generate_id(&self) -> String {
        (**self).generate_id()
    }
}
