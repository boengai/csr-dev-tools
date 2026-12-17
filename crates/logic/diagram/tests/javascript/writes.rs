//! Each write of `codecs/storage.ts` over a store, with the failures of
//! `localStorage`: what it threw, and what the storage held after it.

use std::collections::BTreeMap;

use logic_diagram::{
    DiagramIndexEntry, DiagramSchema, DiagramStorage, Extra, MemoryTextStore, STORAGE_KEY,
    StorageFailure, StoredDiagrams, replace_lone_surrogates, restore_index,
    validate_diagram_schema,
};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::corpus;

#[derive(Deserialize)]
pub(crate) struct Run {
    results: Vec<Outcome>,
    start: Option<String>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Outcome {
    failed: Option<String>,
    storage: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Step {
    fault: Option<String>,
    id: String,
    index: Option<Vec<Value>>,
    now: Option<String>,
    op: String,
    schema: Option<Value>,
}

fn need<T>(value: Option<T>) -> T {
    value.unwrap_or_else(|| panic!("the corpus step lacks a field"))
}

fn schema_of(step: &Step) -> DiagramSchema {
    need(validate_diagram_schema(need(step.schema.as_ref())))
}

fn run(
    storage: &StoredDiagrams<std::rc::Rc<MemoryTextStore>>,
    step: &Step,
) -> Option<&'static str> {
    let result = match step.op.as_str() {
        "saveDiagram" => storage.save_diagram(&step.id, &schema_of(step)),
        "saveDiagramIndex" => {
            let index = restore_index(Some(&Value::Array(need(step.index.clone()))), &Map::new());
            storage.save_index(&index)
        }
        "deleteDiagram" => storage.delete_diagram(&step.id),
        _ => {
            let schema = schema_of(step);
            let now = need(step.now.clone());
            let count = need(u32::try_from(schema.tables.len()).ok());
            let entry = |previous: Option<&DiagramIndexEntry>| DiagramIndexEntry {
                created_at: previous.map_or_else(|| now.clone(), |p| p.created_at.clone()),
                id: step.id.clone(),
                name: step.id.clone(),
                table_count: count,
                updated_at: now.clone(),
                extra: Extra::new(),
            };
            storage
                .save_diagram_with_index(&step.id, &schema, &entry)
                .map(|_| ())
        }
    };
    result.err().map(|failure| match failure {
        StorageFailure::Full => "full",
        StorageFailure::Unavailable => "unavailable",
    })
}

/// Two texts that are the same JSON, or the same text. `main` keeps a lone
/// surrogate it was not asked to touch, and this crate reads it as U+FFFD
/// (ADR-0032 decision 4), so `main`'s text is read that way first, unless a
/// write failed and neither side touched the text.
fn same(ours: &str, main: &str) -> bool {
    if ours == main {
        return true;
    }
    let main = replace_lone_surrogates(main);
    let main = main.as_ref();
    match (
        serde_json::from_str::<Value>(ours),
        serde_json::from_str::<Value>(main),
    ) {
        (Ok(ours), Ok(main)) => ours == main,
        _ => ours == main,
    }
}

#[test]
fn every_write_leaves_the_storage_main_leaves_and_fails_as_main_fails() {
    let runs = corpus().writes;
    assert!(runs.len() > 50);
    let mut failures = 0;
    for run_of in &runs {
        let text = std::rc::Rc::new(
            run_of
                .start
                .as_deref()
                .map_or_else(MemoryTextStore::default, |start| {
                    MemoryTextStore::with(&[(STORAGE_KEY, start)])
                }),
        );
        let storage = StoredDiagrams::new(text.clone(), String::new);
        for (step, outcome) in run_of.steps.iter().zip(&run_of.results) {
            text.block_reads(step.fault.as_deref() == Some("unreadable"));
            text.fail_writes(match step.fault.as_deref() {
                Some("full") => Some(StorageFailure::Full),
                Some("blocked") => Some(StorageFailure::Unavailable),
                _ => None,
            });
            let failed = run(&storage, step);
            failures += usize::from(failed.is_some());
            assert_eq!(
                failed,
                outcome.failed.as_deref(),
                "{} of {:?}",
                step.op,
                run_of.start
            );
            let ours = text.snapshot();
            assert_eq!(
                ours.keys().collect::<Vec<_>>(),
                outcome.storage.keys().collect::<Vec<_>>()
            );
            for (key, main) in &outcome.storage {
                assert!(
                    same(&ours[key], main),
                    "{key} after {} of {:?}:\n{}\n{main}",
                    step.op,
                    run_of.start,
                    ours[key]
                );
            }
        }
    }
    assert!(failures > 20);
}
