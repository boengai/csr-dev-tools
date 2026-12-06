//! `DiagramEditor on a damaged store`: junk put in each place of a store that
//! React wrote. Reading it never writes, and an edit to any diagram it lists, or
//! to none, is saved and read back.

use std::collections::BTreeSet;
use std::rc::Rc;

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{
    BACKUP_KEY, DiagramEditor, DiagramSchema, EditorParts, MemoryTextStore, STORAGE_KEY,
    StoredDiagrams, TimestampMinters,
};
use serde_json::{Value, json};

use crate::fake_codecs::FakeCodecs;
use crate::rig::users_schema;

fn shop() -> Value {
    let column = |id: &str, kind: &str| {
        let flags = json!({ "isForeignKey": false, "isNullable": false, "isPrimaryKey": true, "isUnique": true });
        json!({ "constraints": flags, "id": id, "name": format!("column {id}"), "type": kind })
    };
    let relationship = |id: &str, kind: &str| {
        json!({ "id": id, "relationType": kind, "sourceColumnId": "c_1", "sourceTableId": "t_1",
                "targetColumnId": "c_0", "targetTableId": "t_0" })
    };
    json!({
        "relationships": [relationship("r_1", "1:N"), relationship("r_0", "N:M")],
        "tables": [
            { "columns": [column("c_1", "UUID"), column("c_0", "SERIAL")], "id": "t_1", "name": "users", "position": { "x": 0, "y": 0 } },
            { "columns": [column("c_0", "INT")], "id": "t_0", "name": "orders", "position": { "x": 300, "y": 0 } },
        ],
    })
}

fn store() -> Value {
    let entry = |id: &str, day: u32| {
        json!({ "createdAt": "2026-05-01T00:00:00Z", "id": id, "name": id, "tableCount": 2,
                "updatedAt": format!("2026-05-0{day}T00:00:00Z") })
    };
    let blog = serde_json::to_value(users_schema()).unwrap();
    json!({ "diagrams": { "blog": blog, "shop": shop() }, "index": [entry("blog", 1), entry("shop", 2)] })
}

/// The path to each value in `value`, the value itself and each part of it.
fn paths_in(value: &Value) -> Vec<Vec<String>> {
    let children: Vec<(String, &Value)> = match value {
        Value::Object(fields) => fields
            .iter()
            .map(|(key, child)| (key.clone(), child))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(at, child)| (at.to_string(), child))
            .collect(),
        _ => Vec::new(),
    };
    let mut paths = vec![Vec::new()];
    for (key, child) in children {
        paths.extend(
            paths_in(child)
                .into_iter()
                .map(|path| [vec![key.clone()], path].concat()),
        );
    }
    paths
}

/// `value` with what is at `path` replaced by `junk`, or taken out if it is `None`.
fn damage(value: &Value, path: &[String], junk: Option<&Value>) -> Option<Value> {
    let Some((key, rest)) = path.split_first() else {
        return junk.cloned();
    };
    Some(match value {
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .filter_map(|(name, child)| {
                    let child = if name == key {
                        damage(child, rest, junk)?
                    } else {
                        child.clone()
                    };
                    Some((name.clone(), child))
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .enumerate()
                .filter_map(|(at, child)| {
                    if at.to_string() == *key {
                        damage(child, rest, junk)
                    } else {
                        Some(child.clone())
                    }
                })
                .collect(),
        ),
        other => other.clone(),
    })
}

fn open(text: &Rc<MemoryTextStore>) -> DiagramEditor {
    let storage = StoredDiagrams::new(text.clone(), || "new-diagram".to_owned());
    DiagramEditor::new(EditorParts {
        storage: Box::new(storage),
        codecs: Box::new(FakeCodecs),
        minters: Box::new(TimestampMinters::new(|| 1_780_272_000_000)),
        clock: Box::new(|| "2026-06-01T00:00:00Z".to_owned()),
    })
}

fn assert_unique<'a>(ids: impl Iterator<Item = &'a String>) {
    let ids: Vec<&String> = ids.collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
}

fn export_everything(editor: &DiagramEditor) {
    let exported: DiagramSchema = editor.document().to_schema();
    assert_unique(exported.tables.iter().map(|table| &table.id));
    assert_unique(exported.relationships.iter().map(|relation| &relation.id));
    for table in &exported.tables {
        assert_unique(table.columns.iter().map(|column| &column.id));
    }
    editor.to_dbml();
    editor.to_mermaid();
    editor.to_typescript();
}

fn read_everything(raw: Option<&str>) -> Vec<String> {
    let text = Rc::new(raw.map_or_else(MemoryTextStore::default, |raw| {
        MemoryTextStore::with(&[(STORAGE_KEY, raw)])
    }));
    let mut editor = open(&text);
    editor.bootstrap();
    export_everything(&editor);
    let ids: Vec<String> = editor
        .list_diagrams()
        .into_iter()
        .map(|entry| entry.id)
        .collect();
    for id in &ids {
        editor.load_diagram(id);
        export_everything(&editor);
    }
    assert_eq!(text.writes(), 0, "reading wrote");
    ids
}

fn diagrams_in(raw: Option<&str>) -> Option<serde_json::Map<String, Value>> {
    match serde_json::from_str::<Value>(raw?).ok()?.get("diagrams")? {
        Value::Object(diagrams) => Some(diagrams.clone()),
        _ => None,
    }
}

fn edit_diagram(raw: Option<&str>, id: &str) {
    let text = Rc::new(raw.map_or_else(MemoryTextStore::default, |raw| {
        MemoryTextStore::with(&[(STORAGE_KEY, raw)])
    }));
    let mut editor = open(&text);
    editor.load_diagram(id);
    let before = editor.document().table_order.clone();
    let added = editor.add_table(NewTable {
        name: "added".into(),
        position: None,
    });
    assert!(!before.contains(&added));
    editor.flush();
    assert_eq!(editor.storage_status(), logic_diagram::StorageStatus::Ok);

    let saved_id = editor.document().diagram_id.clone().unwrap_or_default();
    editor.rename_diagram(&saved_id, "Renamed");
    assert_eq!(editor.storage_status(), logic_diagram::StorageStatus::Ok);

    let mut reopened = open(&text);
    reopened.load_diagram(&saved_id);
    let doc = reopened.document();
    assert_eq!(doc.diagram_id.as_deref(), Some(saved_id.as_str()));
    assert_eq!(doc.diagram_name, "Renamed");
    assert_eq!(doc.table_order, [before, vec![added]].concat());

    let mut after = diagrams_in(text.text(STORAGE_KEY).as_deref()).unwrap_or_default();
    match diagrams_in(raw) {
        Some(mut diagrams) => {
            assert!(after.remove(&saved_id).is_some());
            diagrams.remove(&saved_id);
            assert_eq!(after, diagrams);
        }
        None => assert_eq!(text.text(BACKUP_KEY).as_deref(), raw),
    }
}

/// Junk put in each place of the store, one kind of junk to a test so that
/// the tests run side by side.
fn junk_in_every_place(junk: Option<&Value>) {
    let store = store();
    for path in paths_in(&store) {
        let raw = damage(&store, &path, junk).map(|value| value.to_string());
        let ids = read_everything(raw.as_deref());
        let missing = "not-listed".to_owned();
        for id in ids.iter().chain([&missing]) {
            edit_diagram(raw.as_deref(), id);
        }
    }
}

macro_rules! junk_tests {
    ($($name:ident: $junk:expr,)*) => {$(
        #[test]
        fn $name() {
            junk_in_every_place($junk.as_ref());
        }
    )*};
}

junk_tests! {
    null_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(Value::Null),
    a_number_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!(42)),
    a_string_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!("junk")),
    a_prototype_name_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!("toString")),
    an_empty_array_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!([])),
    a_mixed_array_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!([null, 7, {}])),
    an_empty_object_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!({})),
    a_prototype_key_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!({ "toString": 1 })),
    a_boolean_in_any_place_is_read_without_writing_and_an_edit_is_saved: Some(json!(true)),
    a_missing_value_in_any_place_is_read_without_writing_and_an_edit_is_saved: None::<Value>,
}
