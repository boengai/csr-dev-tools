//! Moving between diagrams, and saving.

use super::DiagramEditor;
use crate::document::{DEFAULT_DIAGRAM_NAME, DiagramDocument};
use crate::operations::lifecycle::schema_to_document;
use crate::schema::{DiagramIndexEntry, DiagramSchema, Extra, StorageStatus};

/// `String#trim`: Unicode white space and the byte order mark, but not U+0085.
fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
}

impl DiagramEditor {
    /// Opens the diagram saved under `id`, named as the index names it, after
    /// saving what is not saved of the one it leaves. Nothing happens if there
    /// is none. The open diagram is not read again while it has an edit that
    /// is not saved: that would show its older copy, so it stays, and the save
    /// is tried again.
    pub fn load_diagram(&mut self, id: &str) {
        if let Some(schema) = self.parts.storage.load_diagram(id) {
            self.open_loaded(id, &schema);
        }
    }

    /// Opens `schema`, which was read from the diagram saved under `id`.
    fn open_loaded(&mut self, id: &str, schema: &DiagramSchema) {
        if self.unsaved && self.document.diagram_id.as_deref() == Some(id) {
            self.flush();
            return;
        }
        self.save_before_replace();
        let named = self
            .parts
            .storage
            .load_index()
            .into_iter()
            .find(|entry| entry.id == id);
        let opened = schema_to_document(schema, &DiagramDocument::default());
        let diagram_name = named.map_or(opened.diagram_name.clone(), |entry| entry.name);
        self.apply_lifecycle(DiagramDocument {
            diagram_id: Some(id.to_owned()),
            diagram_name,
            ..opened
        });
    }

    /// Deletes a saved diagram, and empties the document if it was that one.
    /// The edit of another open diagram is saved first. The edit of the diagram
    /// that is deleted is dropped, never written back.
    pub fn delete_diagram(&mut self, id: &str) {
        let is_open = self.document.diagram_id.as_deref() == Some(id);
        if !is_open {
            self.flush();
        }
        if self
            .try_write(|storage| storage.delete_diagram(id))
            .is_none()
        {
            self.notify_index(None);
            return;
        }
        if is_open {
            self.drop_unsaved();
            self.status = StorageStatus::Ok;
            self.apply_lifecycle(DiagramDocument::default());
        } else {
            // The delete may have made room for a save that failed.
            self.retry_failed_save();
        }
        self.notify_index(None);
    }

    /// Renames a saved diagram, and the document if it is that one, which keeps
    /// its edit that is not saved, and saves it under the new name. A name that
    /// is blank is ignored, and so is an id that is not in the index.
    pub fn rename_diagram(&mut self, id: &str, name: &str) {
        let name = trim(name);
        if name.is_empty() {
            return;
        }
        let mut index = self.parts.storage.load_index();
        let Some(entry) = index.iter_mut().find(|entry| entry.id == id) else {
            return;
        };
        // The entry keeps its other fields, those the types do not name too.
        name.clone_into(&mut entry.name);
        if self
            .try_write(|storage| storage.save_index(&index))
            .is_none()
        {
            self.notify_index(None);
            return;
        }
        if self.document.diagram_id.as_deref() == Some(id) {
            self.apply_lifecycle(DiagramDocument {
                diagram_name: name.to_owned(),
                ..self.document.clone()
            });
        }
        self.retry_failed_save();
        self.notify_index(None);
    }

    /// Opens the diagram saved last whose diagram can be read, if there is
    /// one. An entry with no diagram behind it is passed over, and left as it
    /// is: nothing is deleted, rewritten, dated again or saved for it.
    pub fn bootstrap(&mut self) {
        let mut index = self.parts.storage.load_index();
        // Stable, so of entries saved at the same time the first listed is tried first.
        index.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        for entry in index {
            if let Some(schema) = self.parts.storage.load_diagram(&entry.id) {
                self.open_loaded(&entry.id, &schema);
                return;
            }
        }
    }

    /// Replaces the document, which is not a change of the user's. What is not
    /// saved of the one it replaces is saved first.
    pub fn replace_document(&mut self, next: DiagramDocument) {
        self.save_before_replace();
        self.apply_lifecycle(next);
    }

    /// An empty, unsaved diagram, named "Untitled Diagram" or the first of
    /// "Untitled Diagram 2", "... 3" that no saved diagram has. What is not
    /// saved of the open one is saved first, so its name is taken.
    pub fn new_diagram(&mut self) {
        self.save_before_replace();
        let taken = self.parts.storage.load_index();
        let name_of = |count: usize| match count {
            1 => DEFAULT_DIAGRAM_NAME.to_owned(),
            _ => format!("{DEFAULT_DIAGRAM_NAME} {count}"),
        };
        let is_taken = |count: &usize| {
            let name = name_of(*count);
            taken.iter().any(|entry| entry.name == name)
        };
        // With n names taken, one of the first n + 1 candidates is free.
        let count = (1..=taken.len() + 1)
            .find(|count| !is_taken(count))
            .unwrap_or_default();
        let name = name_of(count);
        self.apply_lifecycle(DiagramDocument {
            diagram_name: name,
            ..DiagramDocument::default()
        });
    }

    /// Saves now what is not saved, as the timer does: the diagram and its
    /// index entry, with an id for one that has none yet. A diagram with no id
    /// and no tables is not saved. A failure becomes the storage status and the
    /// document stays unsaved: the next change, flush, call that replaces the
    /// document or write that works tries again.
    pub fn flush(&mut self) {
        if self.unsaved {
            self.save(true);
        }
    }

    /// Saves what is not saved before a call replaces the document, then
    /// forgets it, since it belonged to the old one. If the save fails the
    /// edit cannot be kept: the status then says so and the index listeners
    /// have been told, which the page shows as an alert, so the loss is not
    /// silent. The id the save made is not announced: the listeners hear of the
    /// replacement only.
    pub(super) fn save_before_replace(&mut self) {
        if self.unsaved {
            self.save(false);
            self.drop_unsaved();
        }
    }

    /// One more try at a save that failed earlier, after a write of something
    /// else worked.
    fn retry_failed_save(&mut self) {
        if self.failed_save != StorageStatus::Ok {
            self.flush();
        }
    }

    fn drop_unsaved(&mut self) {
        self.unsaved = false;
        self.failed_save = StorageStatus::Ok;
    }

    fn save(&mut self, announce_document: bool) {
        let document = &self.document;
        if document.diagram_id.is_none() && document.table_order.is_empty() {
            self.unsaved = false;
            return;
        }
        let mut minted = false;
        let id = if let Some(id) = document.diagram_id.clone() {
            id
        } else {
            let id = self.parts.storage.generate_id();
            self.document.diagram_id = Some(id.clone());
            minted = true;
            id
        };
        let schema = self.document.to_schema();
        let now = (self.parts.clock)();
        let name = self.document.diagram_name.clone();
        let table_count = u32::try_from(self.document.table_order.len()).unwrap_or(u32::MAX);
        let entry = |previous: Option<&DiagramIndexEntry>| DiagramIndexEntry {
            id: id.clone(),
            name: name.clone(),
            table_count,
            created_at: previous.map_or_else(|| now.clone(), |entry| entry.created_at.clone()),
            updated_at: now.clone(),
            // The fields the types do not name are kept (ADR-0032 decision 1).
            extra: previous.map_or_else(Extra::new, |entry| entry.extra.clone()),
        };
        let index = self.try_write(|storage| storage.save_diagram_with_index(&id, &schema, &entry));
        if index.is_some() {
            self.unsaved = false;
            self.failed_save = StorageStatus::Ok;
            self.status = StorageStatus::Ok;
        } else {
            self.failed_save = self.status;
        }
        // The index first: a listener that hears of the new id finds its entry.
        self.notify_index(index);
        if minted && announce_document {
            self.notify();
        }
    }
}
