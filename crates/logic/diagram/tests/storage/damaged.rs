//! `codecs/storage.spec.ts` → "partly damaged store": what is stored is read
//! item by item, and what is damaged takes its default.

use logic_diagram::{
    ColumnConstraint, ColumnType, DiagramSchema, DiagramStorage, Extra, Position, SchemaTable,
    TableColumn,
};
use serde_json::{Value, json};

use crate::rig::{rig_seeded, sample_entry};

fn damaged() -> Value {
    json!({
        "diagrams": {
            "a": {
                "relationships": [{ "id": "r", "sourceTableId": "t2", "targetTableId": "gone" }],
                "tables": [{ "columns": [{ "name": "a", "type": "CHAR" }, 7], "name": "users" }, { "columns": "x", "id": "t2" }, null],
            },
            "b": null,
            "c": {},
        },
        "index": 7,
    })
}

pub(crate) fn column_of(id: &str, name: &str) -> Value {
    let flags = json!({ "isForeignKey": false, "isNullable": false, "isPrimaryKey": true, "isUnique": true });
    json!({ "constraints": flags, "id": id, "name": name, "type": "SERIAL" })
}

pub(crate) fn table_of(id: &str, columns: &[Value]) -> Value {
    json!({ "columns": columns, "id": id, "name": id, "position": { "x": 1, "y": 2 } })
}

/// The schema that loading `diagram`, saved as a diagram `a`, gives.
pub(crate) fn load(diagram: &Value) -> DiagramSchema {
    rig_seeded(&json!({ "diagrams": { "a": diagram }, "index": [] }))
        .storage
        .load_diagram("a")
        .expect("the diagram opens")
}

fn named_column(
    id: &str,
    name: &str,
    kind: ColumnType,
    constraints: ColumnConstraint,
) -> TableColumn {
    TableColumn {
        constraints,
        id: id.into(),
        name: name.into(),
        column_type: kind,
        extra: Extra::new(),
    }
}

#[test]
fn the_readable_tables_and_columns_are_kept_and_the_rest_filled_in() {
    let rig = rig_seeded(&damaged());
    let expected = DiagramSchema {
        relationships: vec![],
        tables: vec![
            SchemaTable {
                columns: vec![named_column(
                    "c_0",
                    "a",
                    ColumnType::Other("CHAR".into()),
                    ColumnConstraint::default(),
                )],
                id: "t_0".into(),
                name: "users".into(),
                position: Position::default(),
                extra: Extra::new(),
            },
            SchemaTable {
                columns: vec![],
                id: "t2".into(),
                name: "table".into(),
                position: Position::default(),
                extra: Extra::new(),
            },
        ],
    };
    assert_eq!(rig.storage.load_diagram("a"), Some(expected));
}

#[test]
fn what_is_not_an_object_is_not_a_diagram() {
    for diagram in [
        json!(null),
        json!(42),
        json!("text"),
        json!(true),
        json!([]),
        json!([{}]),
    ] {
        let rig = rig_seeded(&json!({ "diagrams": { "b": diagram }, "index": [] }));
        assert_eq!(rig.storage.load_diagram("b"), None, "{diagram}");
    }
}

#[test]
fn a_diagram_without_lists_is_an_empty_one() {
    assert_eq!(
        rig_seeded(&damaged()).storage.load_diagram("c"),
        Some(DiagramSchema::default())
    );
}

#[test]
fn the_diagrams_whose_index_entries_were_lost_are_listed_again() {
    let ids: Vec<String> = rig_seeded(&damaged())
        .storage
        .load_index()
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, ["a", "c"]);
}

#[test]
fn good_index_entries_are_kept_beside_damaged_ones() {
    let good = serde_json::to_value(sample_entry()).unwrap();
    let rig = rig_seeded(&json!({
        "diagrams": { "diagram-1": {}, "lost": {} },
        "index": [null, { "name": "no id" }, good, { "id": "bare", "name": 7 }],
    }));
    let index = rig.storage.load_index();
    assert_eq!(index[0], sample_entry());
    let rest: Vec<(&str, &str)> = index[1..]
        .iter()
        .map(|e| (e.id.as_str(), e.name.as_str()))
        .collect();
    assert_eq!(
        rest,
        [("bare", "Untitled Diagram"), ("lost", "Untitled Diagram")]
    );
}

#[test]
fn a_lost_diagram_is_older_than_the_known_ones() {
    let good = serde_json::to_value(sample_entry()).unwrap();
    let rig = rig_seeded(&json!({ "diagrams": { "diagram-1": {}, "lost": {} }, "index": [good] }));
    let index = rig.storage.load_index();
    assert!(index[1].updated_at < index[0].updated_at);
    assert_eq!(index[1].created_at, "1970-01-01T00:00:00.000Z");
}

#[test]
fn a_diagram_whose_entry_has_the_id_of_another_is_still_listed() {
    let rig = rig_seeded(&json!({
        "diagrams": { "a": {}, "b": {} },
        "index": [{ "id": "b", "name": "A" }, { "id": "b", "name": "B" }],
    }));
    let listed: Vec<(String, String)> = rig
        .storage
        .load_index()
        .into_iter()
        .map(|e| (e.id, e.name))
        .collect();
    let listed: Vec<(&str, &str)> = listed
        .iter()
        .map(|(id, name)| (id.as_str(), name.as_str()))
        .collect();
    assert_eq!(listed, [("b", "A"), ("b", "B"), ("a", "Untitled Diagram")]);
}

#[test]
fn lost_diagrams_are_listed_in_the_order_javascript_lists_keys() {
    let rig = rig_seeded(&json!({
        "diagrams": { "b": {}, "10": {}, "a": {}, "9": {}, "01": {}, "+5": {}, "0": {} },
        "index": [],
    }));
    let ids: Vec<String> = rig.storage.load_index().into_iter().map(|e| e.id).collect();
    assert_eq!(ids, ["0", "9", "10", "b", "a", "01", "+5"]);
}

#[test]
fn reading_never_writes() {
    let rig = rig_seeded(&damaged());
    let before = rig.text.text(logic_diagram::STORAGE_KEY);
    rig.storage.load_index();
    for id in ["a", "b", "c"] {
        rig.storage.load_diagram(id);
    }
    assert_eq!(rig.text.writes(), 0);
    assert_eq!(rig.text.text(logic_diagram::STORAGE_KEY), before);
}

#[test]
fn damaged_diagrams_stay_as_stored_when_another_is_saved() {
    let rig = rig_seeded(&damaged());
    rig.storage
        .save_diagram("c", &DiagramSchema::default())
        .unwrap();
    let mut diagrams = damaged()["diagrams"].clone();
    diagrams["c"] = serde_json::to_value(DiagramSchema::default()).unwrap();
    assert_eq!(rig.stored()["diagrams"], diagrams);
    assert_eq!(rig.backup(), None);
}

#[test]
fn fields_of_the_store_it_does_not_know_are_kept_when_a_diagram_is_saved() {
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [], "later": 1 }));
    rig.storage
        .save_diagram("c", &DiagramSchema::default())
        .unwrap();
    assert_eq!(rig.stored()["later"], json!(1));
}

#[test]
fn fields_of_an_index_entry_it_does_not_know_are_kept_when_the_index_is_saved() {
    let entry = json!({ "id": "d", "name": "N", "tableCount": 1, "createdAt": "c", "updatedAt": "u", "pinned": true });
    let rig = rig_seeded(&json!({ "diagrams": {}, "index": [entry] }));
    let index = rig.storage.load_index();
    rig.storage.save_index(&index).unwrap();
    assert_eq!(rig.stored()["index"][0]["pinned"], json!(true));
}
