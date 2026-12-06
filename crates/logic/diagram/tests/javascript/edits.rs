//! `DiagramEditor`'s edits, as a script of steps run on `main`'s editor and
//! on this one: what each did to the document and what it gave back.

use std::cell::Cell;
use std::rc::Rc;

use logic_diagram::operations::columns::{ColumnPatch, ConstraintPatch};
use logic_diagram::operations::relations::{NewRelation, RelationPatch};
use logic_diagram::operations::tables::NewTable;
use logic_diagram::{
    ColumnConstraint, ColumnRef, ColumnType, DiagramEditor, EditorParts, Extra, MemoryStorage,
    Position, RelationKind, SequentialMinters, TableColumn,
};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::corpus;
use crate::fake_codecs::FakeCodecs;

#[derive(Deserialize)]
pub(crate) struct Script {
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    changed: bool,
    #[serde(rename = "diagramName")]
    diagram_name: String,
    op: String,
    #[serde(rename = "relationOrder")]
    relation_order: Vec<String>,
    returned: Option<String>,
    schema: Value,
    #[serde(rename = "tableOrder")]
    table_order: Vec<String>,
    #[serde(flatten)]
    arguments: Map<String, Value>,
}

fn text(arguments: &Map<String, Value>, key: &str) -> String {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn position(value: &Value) -> Position {
    Position {
        x: value["x"].as_f64().unwrap(),
        y: value["y"].as_f64().unwrap(),
    }
}

fn reference(value: &Value) -> ColumnRef {
    ColumnRef {
        table_id: value["tableId"].as_str().unwrap().to_owned(),
        column_id: value["columnId"].as_str().unwrap().to_owned(),
    }
}

fn flag(value: &Value, key: &str) -> Option<bool> {
    value.get(key).and_then(Value::as_bool)
}

fn patch_of(value: &Value) -> ColumnPatch {
    ColumnPatch {
        id: value.get("id").map(|id| id.as_str().unwrap().to_owned()),
        name: value
            .get("name")
            .map(|name| name.as_str().unwrap().to_owned()),
        column_type: value
            .get("type")
            .map(|kind| ColumnType::from_text(kind.as_str().unwrap())),
        constraints: value.get("constraints").map(|c| ConstraintPatch {
            is_foreign_key: flag(c, "isForeignKey"),
            is_nullable: flag(c, "isNullable"),
            is_primary_key: flag(c, "isPrimaryKey"),
            is_unique: flag(c, "isUnique"),
        }),
    }
}

fn column_of(value: &Value) -> TableColumn {
    let flags = &value["constraints"];
    TableColumn {
        constraints: ColumnConstraint {
            is_foreign_key: flag(flags, "isForeignKey").unwrap(),
            is_nullable: flag(flags, "isNullable").unwrap(),
            is_primary_key: flag(flags, "isPrimaryKey").unwrap(),
            is_unique: flag(flags, "isUnique").unwrap(),
            extra: Extra::new(),
        },
        id: String::new(),
        name: value["name"].as_str().unwrap().to_owned(),
        column_type: ColumnType::from_text(value["type"].as_str().unwrap()),
        extra: Extra::new(),
    }
}

fn relation_kind(value: &Value) -> RelationKind {
    RelationKind::from_text(value.as_str().unwrap())
}

fn new_relation(a: &Map<String, Value>) -> NewRelation {
    NewRelation {
        from: reference(&a["from"]),
        to: reference(&a["to"]),
        kind: relation_kind(&a["kind"]),
    }
}

fn relation_patch(patch: &Value) -> RelationPatch {
    RelationPatch {
        source: patch.get("source").map(reference),
        target: patch.get("target").map(reference),
        kind: patch.get("kind").map(relation_kind),
    }
}

fn new_table(a: &Map<String, Value>) -> NewTable {
    NewTable {
        name: text(a, "name"),
        position: a.get("position").map(position),
    }
}

/// Runs `step` on `editor` and gives the id it returned.
fn apply(editor: &mut DiagramEditor, step: &Step) -> Option<String> {
    let a = &step.arguments;
    let id = text(a, "id");
    match step.op.as_str() {
        "addTable" => return Some(editor.add_table(new_table(a))),
        "renameTable" => editor.rename_table(&id, &text(a, "name")),
        "moveTable" => editor.move_table(&id, position(&a["position"])),
        "deleteTable" => editor.delete_table(&id),
        "addColumn" => return editor.add_column(&text(a, "table"), column_of(&a["column"])),
        "updateColumn" => {
            editor.update_column(&text(a, "table"), &text(a, "column"), patch_of(&a["patch"]));
        }
        "deleteColumn" => editor.delete_column(&text(a, "table"), &text(a, "column")),
        "addRelation" => return editor.add_relation(new_relation(a)),
        "updateRelation" => editor.update_relation(&id, relation_patch(&a["patch"])),
        "deleteRelation" => editor.delete_relation(&id),
        "setDiagramName" => editor.set_diagram_name(&text(a, "name")),
        _ => editor.new_diagram(),
    }
    None
}

#[test]
fn every_edit_does_to_the_document_what_main_s_editor_does() {
    let scripts = corpus().edits;
    assert!(scripts.len() >= 20);
    let mut changes = 0;
    for script in scripts {
        let parts = EditorParts {
            storage: Box::new(MemoryStorage::default()),
            codecs: Box::new(FakeCodecs),
            minters: Box::new(SequentialMinters::default()),
            clock: Box::new(|| "t".to_owned()),
        };
        let mut editor = DiagramEditor::new(parts);
        let told = Rc::new(Cell::new(0));
        let count = told.clone();
        editor.subscribe(move |_| count.set(count.get() + 1));
        for step in &script.steps {
            let before = told.get();
            let returned = apply(&mut editor, step);
            let doc = editor.document();
            assert_eq!(told.get() > before, step.changed, "{} changed", step.op);
            changes += usize::from(step.changed);
            assert_eq!(returned, step.returned, "{} returned", step.op);
            assert_eq!(
                serde_json::to_value(doc.to_schema()).unwrap(),
                step.schema,
                "{} schema",
                step.op
            );
            assert_eq!(doc.table_order, step.table_order, "{} tables", step.op);
            assert_eq!(
                doc.relation_order, step.relation_order,
                "{} relations",
                step.op
            );
            assert_eq!(doc.diagram_name, step.diagram_name, "{} name", step.op);
        }
    }
    assert!(changes > 200);
}
