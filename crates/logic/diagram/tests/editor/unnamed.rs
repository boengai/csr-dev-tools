//! `editor.store-edges.spec.ts` › "fields the types do not name, on tables and
//! relationships" (#835). The diagrams are stored values, so that what `main`
//! reads after a rollback is the value looked at: the diagram as the editor
//! saved it, whole.

use logic_diagram::operations::lifecycle::schema_to_document;
use logic_diagram::operations::relations::RelationPatch;
use logic_diagram::{
    ColumnConstraint, ColumnRef, ColumnType, DiagramDocument, Extra, Position, RelationKind,
    SqlDialect, TableColumn, export_json, parse_text, restore_schema,
};
use serde_json::{Value, json};

use crate::rig::{Rig, rig, stored_rig, stored_value};

fn column(id: &str, name: &str) -> Value {
    json!({
        "constraints": {
            "isForeignKey": false,
            "isNullable": false,
            "isPrimaryKey": id == "c1",
            "isUnique": false
        },
        "id": id,
        "name": name,
        "type": "INT"
    })
}

/// What a newer or older build may have stored: fields the types do not name.
fn with_extras() -> Value {
    json!({
        "relationships": [{
            "id": "r1",
            "label": "owns",
            "note": { "pinned": true },
            "relationType": "1:N",
            "sourceColumnId": "c1",
            "sourceTableId": "t1",
            "targetColumnId": "c2",
            "targetTableId": "t2"
        }],
        "tables": [
            {
                "color": "red",
                "columns": [column("c1", "id")],
                "id": "t1",
                "meta": { "tags": ["a"] },
                "name": "users",
                "position": { "x": 0, "y": 0 }
            },
            { "columns": [column("c2", "user_id")], "id": "t2", "name": "posts", "position": { "x": 300, "y": 0 } }
        ]
    })
}

fn store_of(diagram: &Value) -> Value {
    json!({
        "diagrams": { "d1": diagram },
        "index": [{
            "createdAt": "2026-01-01T00:00:00Z",
            "id": "d1",
            "name": "d1",
            "tableCount": 2,
            "updatedAt": "2026-05-01T00:00:00Z"
        }]
    })
}

fn open() -> (Rig, std::rc::Rc<logic_diagram::MemoryTextStore>) {
    let (mut rig, text) = stored_rig(&store_of(&with_extras()));
    rig.editor.bootstrap();
    (rig, text)
}

fn saved(text: &logic_diagram::MemoryTextStore) -> Value {
    stored_value(text)["diagrams"]["d1"].clone()
}

#[test]
fn survive_a_load_and_a_save_without_an_edit_to_them() {
    let (mut rig, text) = open();
    rig.editor.set_diagram_name("Renamed");
    rig.editor.flush();
    // Written back whole, as `main`'s `documentToSchema` writes it.
    assert_eq!(saved(&text), with_extras());
}

#[test]
fn survive_renaming_and_moving_a_table_and_editing_a_relationship() {
    let (mut rig, text) = open();
    rig.editor.rename_table("t1", "people");
    rig.editor.move_table("t1", Position { x: 40.0, y: 50.0 });
    let added = rig.editor.add_column(
        "t2",
        TableColumn {
            constraints: ColumnConstraint::default(),
            id: String::new(),
            name: "extra".into(),
            column_type: ColumnType::from_text("TEXT"),
            extra: Extra::new(),
        },
    );
    let added = added.unwrap_or_default();
    rig.editor.update_relation(
        "r1",
        RelationPatch {
            kind: Some(RelationKind::ManyToMany),
            source: Some(ColumnRef {
                table_id: "t1".into(),
                column_id: "c1".into(),
            }),
            target: Some(ColumnRef {
                table_id: "t2".into(),
                column_id: added.clone(),
            }),
        },
    );
    rig.editor.flush();
    let diagram = saved(&text);
    let first = &diagram["tables"][0];
    assert_eq!(first["color"], "red");
    assert_eq!(first["meta"], json!({ "tags": ["a"] }));
    assert_eq!(first["name"], "people");
    assert_eq!(first["position"], json!({ "x": 40, "y": 50 }));
    assert_eq!(
        diagram["relationships"][0],
        json!({
            "id": "r1",
            "label": "owns",
            "note": { "pinned": true },
            "relationType": "N:M",
            "sourceColumnId": "c1",
            "sourceTableId": "t1",
            "targetColumnId": added,
            "targetTableId": "t2"
        })
    );
}

/// A stored relationship field named `source`, `target` or `kind` is lost: the
/// editor's relation uses those names for its own fields (`main`'s known limit).
/// What it names is written once, under the stored names.
#[test]
fn a_stored_copy_of_a_field_the_editor_renames_is_not_kept() {
    let mut diagram = with_extras();
    diagram["relationships"][0]["kind"] = json!("old");
    diagram["relationships"][0]["source"] = json!({ "tableId": "x", "columnId": "y" });
    diagram["relationships"][0]["target"] = json!(1);
    let (mut rig, text) = stored_rig(&store_of(&diagram));
    rig.editor.bootstrap();
    rig.editor.set_diagram_name("Renamed");
    rig.editor.flush();
    assert_eq!(saved(&text), with_extras());
}

#[test]
fn survive_a_json_file_export_and_import_of_the_same_diagram() {
    let (first, _) = open();
    let file: Value = parse_text(&export_json(first.editor.document())).unwrap_or_default();
    let (mut other, _) = rig();
    assert!(other.editor.load_from_exported_json(&file, "Imported"));
    let again = serde_json::to_value(other.editor.document().to_schema()).unwrap();
    assert_eq!(again["tables"][0]["color"], "red");
    assert_eq!(again["relationships"][0]["label"], "owns");
    assert_eq!(again, with_extras());
}

#[test]
fn do_not_change_dbml_sql_mermaid_or_typescript_output() {
    let mut bare = with_extras();
    for table in bare["tables"].as_array_mut().into_iter().flatten() {
        table
            .as_object_mut()
            .map(|t| (t.remove("color"), t.remove("meta")));
    }
    for link in bare["relationships"].as_array_mut().into_iter().flatten() {
        link.as_object_mut()
            .map(|l| (l.remove("label"), l.remove("note")));
    }
    let (mut plain, _) = rig();
    let (mut extras, _) = rig();
    assert!(plain.editor.load_from_exported_json(&bare, "x"));
    assert!(extras.editor.load_from_exported_json(&with_extras(), "x"));
    assert_eq!(extras.editor.to_dbml(), plain.editor.to_dbml());
    for dialect in [
        SqlDialect::Mysql,
        SqlDialect::Postgresql,
        SqlDialect::Sqlite,
    ] {
        assert_eq!(extras.editor.to_sql(dialect), plain.editor.to_sql(dialect));
    }
    assert_eq!(extras.editor.to_mermaid(), plain.editor.to_mermaid());
    assert_eq!(extras.editor.to_typescript(), plain.editor.to_typescript());
    assert_ne!(extras.editor.to_dbml(), "");
}

#[test]
fn do_not_appear_on_tables_built_by_sync_to_diagram_an_import_or_a_merge() {
    let (mut rig, _) = open();
    rig.editor.set_dbml_text("Table fresh {\n  id int [pk]\n}");
    rig.editor.apply_dbml_now();
    let built = serde_json::to_value(rig.editor.document().to_schema()).unwrap();
    assert!(
        built["tables"]
            .as_array()
            .is_some_and(|tables| !tables.is_empty())
    );
    for table in built["tables"].as_array().into_iter().flatten() {
        assert!(table.get("color").is_none());
    }
    assert_eq!(built["relationships"], json!([]));

    let (mut merging, _) = open();
    merging.editor.import_from_sql(
        "CREATE TABLE extra (id INT PRIMARY KEY);",
        SqlDialect::Postgresql,
        true,
    );
    let merged = serde_json::to_value(merging.editor.document().to_schema()).unwrap();
    let tables = merged["tables"].as_array().cloned().unwrap_or_default();
    assert_eq!(tables.len(), 3);
    assert_eq!(tables[0]["color"], "red");
    assert!(tables[2].get("color").is_none());
}

#[test]
fn schema_to_document_keeps_them_on_both_and_to_schema_writes_them_back() {
    let stored = with_extras();
    let map = stored.as_object().cloned().unwrap_or_default();
    let schema = restore_schema(&map);
    let document = schema_to_document(&schema, &DiagramDocument::default());
    assert_eq!(serde_json::to_value(document.to_schema()).unwrap(), stored);
}
