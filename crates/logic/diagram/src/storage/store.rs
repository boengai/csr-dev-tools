//! The value saved under `STORAGE_KEY`, read and written whole.

use serde_json::{Map, Value};

use crate::json::replace_lone_surrogates;
use crate::restore::restore_index;
use crate::schema::DiagramIndexEntry;

/// The index and the diagrams, and every other field the value holds, which is
/// written back as it was found.
pub(super) struct Store {
    stored: Map<String, Value>,
    /// Each diagram as stored: one that is damaged stays so until it is saved.
    pub(super) diagrams: Map<String, Value>,
    pub(super) index: Vec<DiagramIndexEntry>,
}

/// What `STORAGE_KEY` held: a store, or text that is not one.
pub(super) enum Read {
    Store(Store),
    Corrupt(String),
    /// JSON that is not damaged but that the parser cannot hold: nested deeper
    /// than it reads, or a number beyond an `f64` (`1e400`). `main` reads it,
    /// so it is left as it is, as a store that cannot be read is.
    Unsupported,
}

/// Whether the parser refused JSON that is well formed (`serde_json`'s two limits).
fn is_beyond_the_parser(message: &str) -> bool {
    message.starts_with("recursion limit exceeded") || message.starts_with("number out of range")
}

impl Store {
    pub(super) fn empty() -> Self {
        Self {
            stored: Map::new(),
            diagrams: Map::new(),
            index: Vec::new(),
        }
    }

    /// The store `raw` holds, if it is JSON, an object, with a `diagrams`
    /// object. A missing or damaged index is rebuilt from the diagrams.
    pub(super) fn read(raw: &str) -> Read {
        let stored = match serde_json::from_str::<Value>(&replace_lone_surrogates(raw)) {
            Ok(Value::Object(stored)) => stored,
            Err(error) if is_beyond_the_parser(&error.to_string()) => {
                return Read::Unsupported;
            }
            _ => return Read::Corrupt(raw.to_owned()),
        };
        let Some(Value::Object(diagrams)) = stored.get("diagrams").cloned() else {
            return Read::Corrupt(raw.to_owned());
        };
        let index = restore_index(stored.get("index"), &diagrams);
        Read::Store(Self {
            stored,
            diagrams,
            index,
        })
    }

    /// The text to save: the value as it was read, with the diagrams and the
    /// index as they are now.
    pub(super) fn to_text(&self) -> String {
        let mut value = self.stored.clone();
        value.insert("diagrams".to_owned(), Value::Object(self.diagrams.clone()));
        let index = serde_json::to_value(&self.index).unwrap_or_default();
        value.insert("index".to_owned(), index);
        Value::Object(value).to_string()
    }
}
