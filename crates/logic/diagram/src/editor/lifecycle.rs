//! Moving between diagrams, and saving.

use super::DiagramEditor;
use crate::document::{DEFAULT_DIAGRAM_NAME, DiagramDocument};
use crate::operations::lifecycle::schema_to_document;
use crate::schema::DiagramIndexEntry;

/// `String#trim`: Unicode white space and the byte order mark, but not U+0085.
fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}'))
}

impl DiagramEditor {
    /// Opens the diagram saved under `id`, named as the index names it. Nothing
    /// happens if there is none.
    pub fn load_diagram(&mut self, id: &str) {
        let Some(schema) = self.parts.storage.load_diagram(id) else {
            return;
        };
        let named = self
            .parts
            .storage
            .load_index()
            .into_iter()
            .find(|entry| entry.id == id);
        let opened = schema_to_document(&schema, &DiagramDocument::default());
        let diagram_name = named.map_or(opened.diagram_name.clone(), |entry| entry.name);
        self.apply_lifecycle(DiagramDocument {
            diagram_id: Some(id.to_owned()),
            diagram_name,
            ..opened
        });
    }

    /// Deletes a saved diagram, and empties the document if it was that one.
    pub fn delete_diagram(&mut self, id: &str) {
        if self
            .try_write(|storage| storage.delete_diagram(id))
            .is_some()
            && self.document.diagram_id.as_deref() == Some(id)
        {
            self.apply_lifecycle(DiagramDocument::default());
        }
        self.notify_index(None);
    }

    /// Renames a saved diagram, and the document if it is that one. A name that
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
        name.clone_into(&mut entry.name);
        if self
            .try_write(|storage| storage.save_index(&index))
            .is_some()
            && self.document.diagram_id.as_deref() == Some(id)
        {
            self.apply_lifecycle(DiagramDocument {
                diagram_name: name.to_owned(),
                ..self.document.clone()
            });
        }
        self.notify_index(None);
    }

    /// Opens the diagram saved last, if there is one.
    pub fn bootstrap(&mut self) {
        let index = self.parts.storage.load_index();
        let latest = index.iter().reduce(|latest, entry| {
            if entry.updated_at > latest.updated_at {
                entry
            } else {
                latest
            }
        });
        if let Some(latest) = latest {
            self.load_diagram(&latest.id);
        }
    }

    /// Replaces the document, which is not a change of the user's.
    pub fn replace_document(&mut self, next: DiagramDocument) {
        self.apply_lifecycle(next);
    }

    /// An empty, unsaved diagram, named "Untitled Diagram" or the first of
    /// "Untitled Diagram 2", "... 3" that no saved diagram has.
    pub fn new_diagram(&mut self) {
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

    /// Saves now what is due to be saved, as the timer does: the diagram and
    /// its index entry, with an id for one that has none yet. A diagram with no
    /// id and no tables is not saved. A failure becomes the storage status,
    /// and the next change tries again.
    pub fn flush(&mut self) {
        if !std::mem::take(&mut self.autosave_pending) {
            return;
        }
        let document = &self.document;
        if document.diagram_id.is_none() && document.table_order.is_empty() {
            return;
        }
        let id = if let Some(id) = document.diagram_id.clone() {
            id
        } else {
            let id = self.parts.storage.generate_id();
            self.document.diagram_id = Some(id.clone());
            self.notify();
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
            extra: crate::schema::Extra::new(),
        };
        let index = self.try_write(|storage| storage.save_diagram_with_index(&id, &schema, &entry));
        self.notify_index(index);
    }
}
