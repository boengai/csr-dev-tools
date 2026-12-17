//! `loadDiagramIndex` and `loadDiagram` over each stored text.

use logic_diagram::{DiagramStorage, MemoryTextStore, STORAGE_KEY, StoredDiagrams};
use serde::Deserialize;
use serde_json::Value;

use crate::corpus;

#[derive(Deserialize)]
pub(crate) struct Row {
    pub(crate) diagrams: Vec<(String, Value)>,
    pub(crate) index: Vec<Value>,
    pub(crate) text: Option<String>,
}

pub(crate) fn storage_over(text: Option<&str>) -> StoredDiagrams<MemoryTextStore> {
    let store = text.map_or_else(MemoryTextStore::default, |text| {
        MemoryTextStore::with(&[(STORAGE_KEY, text)])
    });
    StoredDiagrams::new(store, String::new)
}

/// `value` is a count that fits, as this crate reads one: whole, from 0 to the
/// most a `u32` holds.
pub(crate) fn is_count(value: &Value) -> bool {
    value.as_u64().is_some_and(|n| u32::try_from(n).is_ok())
        || value
            .as_f64()
            .is_some_and(|n| n.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&n))
}

/// What `main` read as the index, with the counts that are not counts as 0:
/// the one difference of the index (see `differences`).
pub(crate) fn as_read_here(mut index: Vec<Value>) -> Vec<Value> {
    for entry in &mut index {
        if !is_count(&entry["tableCount"]) {
            entry["tableCount"] = Value::from(0);
        }
    }
    index
}

#[test]
fn every_stored_text_is_read_as_main_reads_it() {
    let corpus = corpus();
    assert!(corpus.restore.len() > 300);
    for row in &corpus.restore {
        let storage = storage_over(row.text.as_deref());
        let index = serde_json::to_value(storage.load_index()).unwrap();
        assert_eq!(
            index,
            Value::Array(as_read_here(row.index.clone())),
            "index of {:?}",
            row.text
        );
        let listed = row
            .index
            .iter()
            .filter_map(|e| e["id"].as_str().map(str::to_owned));
        let mut ids: Vec<String> = Vec::new();
        for id in listed.chain(corpus.probes.iter().cloned()) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        let opened: Vec<(String, Value)> = ids
            .into_iter()
            .filter_map(|id| {
                Some((
                    id.clone(),
                    serde_json::to_value(storage.load_diagram(&id)?).unwrap(),
                ))
            })
            .collect();
        let main: Vec<(String, Value)> = row.diagrams.clone();
        assert_eq!(opened, main, "diagrams of {:?}", row.text);
    }
}
