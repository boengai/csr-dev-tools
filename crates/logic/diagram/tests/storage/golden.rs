//! The stored-value contract (#38) for DB Diagram: each golden entry of the
//! `diagram` reader, which React wrote or damaged by hand, is read as React
//! reads it, and saved as React's autosave saves it.

use std::collections::BTreeMap;

use logic_diagram::{BACKUP_KEY, DiagramIndexEntry, DiagramStorage, Extra, STORAGE_KEY};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::rig::rig_with;

const GOLDEN: &str = include_str!("../../../../../e2e/stored-values/golden.json");
/// The fixed clock of the capture.
const NOW: &str = "2026-11-27T09:00:00.000Z";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: String,
    reader: String,
    stored: BTreeMap<String, String>,
    expected: Value,
    storage_after_write: Option<BTreeMap<String, String>>,
}

#[derive(Deserialize)]
struct Golden {
    entries: Vec<Entry>,
}

fn entries() -> Vec<Entry> {
    let golden: Golden = serde_json::from_str(GOLDEN).unwrap();
    golden
        .entries
        .into_iter()
        .filter(|entry| entry.reader == "diagram")
        .collect()
}

fn opened(entry: &Entry) -> crate::rig::Rig {
    let stored: Vec<(&str, &str)> = entry
        .stored
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    rig_with(&stored)
}

#[test]
fn there_are_golden_entries_for_the_diagram_store() {
    assert!(entries().len() >= 7);
}

#[test]
fn each_is_read_as_react_reads_it() {
    for entry in entries() {
        let rig = opened(&entry);
        let index = rig.storage.load_index();
        let diagrams: Map<String, Value> = index
            .iter()
            .map(|listed| {
                let schema = rig.storage.load_diagram(&listed.id);
                (listed.id.clone(), serde_json::to_value(schema).unwrap())
            })
            .collect();
        let read = serde_json::json!({ "diagrams": diagrams, "index": index });
        assert_eq!(read, entry.expected, "{}", entry.id);
        assert_eq!(rig.text.writes(), 0, "{} wrote while reading", entry.id);
    }
}

#[test]
fn each_is_saved_as_react_saves_it() {
    for entry in entries()
        .iter()
        .filter(|entry| entry.storage_after_write.is_some())
    {
        let rig = opened(entry);
        for listed in rig.storage.load_index() {
            let Some(schema) = rig.storage.load_diagram(&listed.id) else {
                continue;
            };
            let count = u32::try_from(schema.tables.len()).unwrap();
            let next = |previous: Option<&DiagramIndexEntry>| DiagramIndexEntry {
                created_at: previous
                    .map_or_else(|| NOW.to_owned(), |previous| previous.created_at.clone()),
                id: listed.id.clone(),
                name: listed.name.clone(),
                table_count: count,
                updated_at: NOW.to_owned(),
                extra: Extra::new(),
            };
            rig.storage
                .save_diagram_with_index(&listed.id, &schema, &next)
                .unwrap();
        }
        rig.storage.save_index(&rig.storage.load_index()).unwrap();

        let want = entry.storage_after_write.as_ref().unwrap();
        let wrote = |key: &str| rig.text.text(key);
        assert_eq!(
            wrote(BACKUP_KEY).as_ref(),
            want.get(BACKUP_KEY),
            "{} backup",
            entry.id
        );
        let store: Value = serde_json::from_str(&wrote(STORAGE_KEY).unwrap_or_default()).unwrap();
        let golden: Value = serde_json::from_str(&want[STORAGE_KEY]).unwrap();
        assert_eq!(store, golden, "{}", entry.id);
    }
}
