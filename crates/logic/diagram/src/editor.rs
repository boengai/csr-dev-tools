//! The editor: one document, the changes made to it, and where it is saved
//! (`src/diagram/editor.ts`).
//!
//! It has no timer and no clock of its own. After a change [`autosave_pending`]
//! says a save is due; the caller restarts a [`AUTOSAVE_MS`] timer on each change
//! and calls [`flush`] when it fires, and on leaving the page.
//!
//! [`autosave_pending`]: DiagramEditor::autosave_pending
//! [`flush`]: DiagramEditor::flush

mod edit;
mod lifecycle;

use crate::codecs::Codecs;
use crate::document::DiagramDocument;
use crate::minters::IdMinters;
use crate::operations::dbml::regenerate_dbml;
use crate::schema::{DiagramIndexEntry, StorageFailure, StorageStatus};
use crate::storage::DiagramStorage;

/// The quiet time after the last change before a save, in milliseconds.
pub const AUTOSAVE_MS: u32 = 3000;

/// Tells a listener's subscription apart, to end it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subscription(u32);

type DocumentListener = Box<dyn FnMut(&DiagramDocument)>;
type IndexListener = Box<dyn FnMut(&[DiagramIndexEntry])>;

/// What the editor works with, apart from the document.
pub struct EditorParts {
    pub storage: Box<dyn DiagramStorage>,
    pub codecs: Box<dyn Codecs>,
    pub minters: Box<dyn IdMinters>,
    /// The time as saved in an index entry, an ISO 8601 text.
    pub clock: Box<dyn Fn() -> String>,
}

pub struct DiagramEditor {
    document: DiagramDocument,
    parts: EditorParts,
    status: StorageStatus,
    autosave_pending: bool,
    next_subscription: u32,
    listeners: Vec<(Subscription, DocumentListener)>,
    index_listeners: Vec<(Subscription, IndexListener)>,
}

impl DiagramEditor {
    /// An editor holding an empty document.
    pub fn new(parts: EditorParts) -> Self {
        Self::with_document(parts, DiagramDocument::default())
    }

    pub fn with_document(parts: EditorParts, document: DiagramDocument) -> Self {
        Self {
            document,
            parts,
            status: StorageStatus::Ok,
            autosave_pending: false,
            next_subscription: 0,
            listeners: Vec::new(),
            index_listeners: Vec::new(),
        }
    }

    pub const fn document(&self) -> &DiagramDocument {
        &self.document
    }

    /// `Ok` until a storage write fails, and again after the next one works.
    /// A change is announced to the index listeners.
    pub const fn storage_status(&self) -> StorageStatus {
        self.status
    }

    /// The saved diagrams, as listed in storage.
    pub fn list_diagrams(&self) -> Vec<DiagramIndexEntry> {
        self.parts.storage.load_index()
    }

    /// Whether a change has not been saved yet, and a save is due.
    pub const fn autosave_pending(&self) -> bool {
        self.autosave_pending
    }

    fn new_subscription(&mut self) -> Subscription {
        self.next_subscription += 1;
        Subscription(self.next_subscription)
    }

    /// Calls `listener` with the document after each change to it.
    pub fn subscribe(&mut self, listener: impl FnMut(&DiagramDocument) + 'static) -> Subscription {
        let subscription = self.new_subscription();
        self.listeners.push((subscription, Box::new(listener)));
        subscription
    }

    /// Calls `listener` with the list of saved diagrams after it changes, and
    /// after a write fails.
    pub fn subscribe_to_index(
        &mut self,
        listener: impl FnMut(&[DiagramIndexEntry]) + 'static,
    ) -> Subscription {
        let subscription = self.new_subscription();
        self.index_listeners
            .push((subscription, Box::new(listener)));
        subscription
    }

    pub fn unsubscribe(&mut self, subscription: Subscription) {
        self.listeners.retain(|(each, _)| *each != subscription);
        self.index_listeners
            .retain(|(each, _)| *each != subscription);
    }

    /// Ends the editor: no save is due, and nothing is called again.
    pub fn dispose(&mut self) {
        self.autosave_pending = false;
        self.listeners.clear();
        self.index_listeners.clear();
    }

    fn notify(&mut self) {
        for (_, listener) in &mut self.listeners {
            listener(&self.document);
        }
    }

    fn notify_index(&mut self, index: Option<Vec<DiagramIndexEntry>>) {
        let index = index.unwrap_or_else(|| self.parts.storage.load_index());
        for (_, listener) in &mut self.index_listeners {
            listener(&index);
        }
    }

    /// A user's change: the next document, and a save due.
    fn commit(&mut self, next: DiagramDocument) {
        self.document = next;
        self.notify();
        self.autosave_pending = true;
    }

    /// A move between diagrams: the document is replaced and announced, with no
    /// save due and no DBML regenerated, so it does not count as an edit.
    fn apply_lifecycle(&mut self, next: DiagramDocument) {
        self.document = next;
        self.notify();
    }

    /// A change to the diagram's tables or relations, with the DBML text
    /// regenerated from it unless the user is editing the text. `None` is no
    /// change, and then nothing happens. That way a draft in the DBML editor is
    /// not overwritten by each change of the diagram, until it is synced.
    fn commit_structural(&mut self, next: Option<DiagramDocument>) {
        let Some(next) = next else { return };
        let next = match next.dbml_source {
            crate::document::DbmlSource::Editor => next,
            crate::document::DbmlSource::Diagram => regenerate_dbml(&next, &*self.parts.codecs),
        };
        self.commit(next);
    }

    /// Runs a storage write and records how it went. A failure is a status
    /// the page can show, never a panic, and the document stays in memory.
    fn try_write<T>(
        &mut self,
        write: impl FnOnce(&dyn DiagramStorage) -> Result<T, StorageFailure>,
    ) -> Option<T> {
        match write(&*self.parts.storage) {
            Ok(done) => {
                self.status = StorageStatus::Ok;
                Some(done)
            }
            Err(failure) => {
                self.status = failure.into();
                None
            }
        }
    }
}
