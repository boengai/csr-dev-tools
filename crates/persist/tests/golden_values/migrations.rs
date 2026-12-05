//! The golden values of the three Tool migrations: what opening the Tool
//! leaves in storage, byte for byte, and what it then reads.

use persist::{
    MemoryStore, Saved, Store, migrate_json_schema_bag, migrate_jsonpath_bag, migrate_mermaid_draft,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::contract::{Entry, golden};
use crate::shapes::{JsonPath, JsonSchema, Source};

const MERMAID: &str = "csr-dev-tools-mermaid-renderer";
const SCHEMA: &str = "csr-dev-tools-json-schema-validator";
const PATH: &str = "csr-dev-tools-jsonpath-evaluator-v2";

/// The entries of the keys a migration writes. The handoff is `handoff`'s.
pub(crate) fn is_migrating(entry: &Entry) -> bool {
    [MERMAID, SCHEMA, PATH].contains(&entry.key.as_str()) && entry.shape != "handoff"
}

fn read<T: Serialize + DeserializeOwned + Default>(store: &dyn Store, key: &str) -> String {
    let (_, value) = Saved::<T>::read(store, key);
    serde_json::to_string(&value).unwrap_or_default()
}

fn open(store: &MemoryStore, key: &str) -> String {
    match key {
        MERMAID => {
            migrate_mermaid_draft(store, "csr-dev-tools-mermaid-renderer-code", key);
            read::<Source>(store, key)
        }
        SCHEMA => {
            migrate_json_schema_bag(store, key);
            read::<JsonSchema>(store, key)
        }
        _ => {
            let legacy = "csr-dev-tools-jsonpath-evaluator";
            migrate_jsonpath_bag(store, legacy, key, &JsonPath::default().expression);
            read::<JsonPath>(store, key)
        }
    }
}

#[test]
fn every_migration_leaves_what_react_leaves_and_restores_what_react_restores() {
    let entries = golden().unwrap().entries.into_iter();
    let entries: Vec<Entry> = entries.filter(is_migrating).collect();
    assert_eq!(entries.len(), 15);
    for entry in entries {
        let store: MemoryStore = entry.stored.clone().into_iter().collect();
        let restored = open(&store, &entry.key);
        let after_open = entry.storage_after_open.as_ref().unwrap_or(&entry.stored);
        assert_eq!(&store.snapshot(), after_open, "{}", entry.id);
        assert_eq!(restored, entry.expected.to_string(), "{}", entry.id);

        // Opening the Tool again changes nothing.
        open(&store, &entry.key);
        assert_eq!(&store.snapshot(), after_open, "{}: opened twice", entry.id);
    }
}
