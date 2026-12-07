//! What the editor and the Mermaid handoff reach the browser through:
//! `localStorage`, the time and the random bytes.

use logic_diagram::{
    DiagramCodecs, DiagramEditor, EditorParts, StorageFailure, StoredDiagrams, TextStore,
    TimestampMinters, diagram_id, iso_time,
};
use persist::{ReadFailed, Store, WriteFailed};
use platform::Error;

/// `localStorage`, through `platform`.
pub(crate) struct LocalStore;

/// A browser names the exception it throws for a full store in two ways; any
/// other refusal is a store that cannot be used.
pub(crate) fn failure(error: &Error) -> StorageFailure {
    let full = ["QuotaExceededError", "NS_ERROR_DOM_QUOTA_REACHED"];
    match error {
        Error::Browser { message, .. } if full.iter().any(|name| message.starts_with(name)) => {
            StorageFailure::Full
        }
        _ => StorageFailure::Unavailable,
    }
}

impl TextStore for LocalStore {
    fn get(&self, key: &str) -> Result<Option<String>, StorageFailure> {
        platform::storage::get(key).map_err(|error| failure(&error))
    }

    fn set(&self, key: &str, text: &str) -> Result<(), StorageFailure> {
        platform::storage::set(key, text).map_err(|error| failure(&error))
    }
}

impl Store for LocalStore {
    fn get(&self, key: &str) -> Result<Option<String>, ReadFailed> {
        platform::storage::get(key).map_err(|_| ReadFailed)
    }

    fn set(&self, key: &str, text: &str) -> Result<(), WriteFailed> {
        platform::storage::set(key, text).map_err(|_| WriteFailed)
    }

    fn remove(&self, key: &str) {
        // A key that cannot be removed stays, as a failed write does.
        drop(platform::storage::remove(key));
    }
}

/// `Date.now()`, or 0 off the browser.
pub(crate) fn now() -> i64 {
    platform::date::now().unwrap_or_default()
}

fn now_unsigned() -> u64 {
    u64::try_from(now()).unwrap_or_default()
}

fn new_diagram_id() -> String {
    let mut random = [0; 8];
    // Without random bytes the time alone still tells the ids of one person's
    // diagrams apart.
    drop(platform::random::fill(&mut random));
    diagram_id(now_unsigned(), u64::from_le_bytes(random))
}

/// An editor over the saved diagrams, holding an empty document.
pub(crate) fn editor() -> DiagramEditor {
    DiagramEditor::new(EditorParts {
        storage: Box::new(StoredDiagrams::new(LocalStore, new_diagram_id)),
        codecs: Box::new(DiagramCodecs),
        minters: Box::new(TimestampMinters::new(now_unsigned)),
        clock: Box::new(|| iso_time(now())),
    })
}
