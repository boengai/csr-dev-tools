//! `editor.spec.ts`, and the DBML and import cases of `editor.persistence.spec.ts`.

use logic_diagram::operations::tables::NewTable;
use logic_diagram::{DbmlSource, DiagramDocument};

use crate::rig::{counter, rig, users_schema};

fn new_table(name: &str) -> NewTable {
    NewTable {
        name: name.into(),
        position: None,
    }
}

#[test]
fn an_editor_starts_with_an_empty_document() {
    assert_eq!(rig().0.editor.document(), &DiagramDocument::default());
}

#[test]
fn subscribers_are_told_of_a_replaced_document_and_not_before_or_after_they_leave() {
    let (mut rig, _) = rig();
    let (count, bump) = counter();
    let seen = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let seen_by = seen.clone();
    let subscription = rig.editor.subscribe(move |doc| {
        bump();
        seen_by.replace(doc.diagram_name.clone());
    });
    assert_eq!(count.get(), 0);
    let next = DiagramDocument {
        diagram_name: "Renamed".into(),
        ..rig.editor.document().clone()
    };
    rig.editor.replace_document(next.clone());
    assert_eq!((count.get(), seen.borrow().as_str()), (1, "Renamed"));
    rig.editor.unsubscribe(subscription);
    rig.editor.replace_document(DiagramDocument {
        diagram_name: "Again".into(),
        ..next
    });
    assert_eq!(count.get(), 1);
}

#[test]
fn a_table_is_added_with_an_id_and_the_subscribers_told_once() {
    let (mut rig, _) = rig();
    let (count, bump) = counter();
    rig.editor.subscribe(move |_| bump());
    let id = rig.editor.add_table(new_table("users"));
    assert_ne!(id.len(), 0);
    assert_eq!(count.get(), 1);
    assert_eq!(rig.editor.document().tables[&id].name, "users");
}

#[test]
fn renaming_a_table_that_is_not_there_tells_no_one_and_asks_for_no_save() {
    let (mut rig, _) = rig();
    let (count, bump) = counter();
    rig.editor.subscribe(move |_| bump());
    rig.editor.rename_table("missing", "x");
    assert_eq!(count.get(), 0);
    assert!(!rig.editor.autosave_pending());
}

#[test]
fn a_change_regenerates_the_dbml_while_it_is_the_diagrams_own() {
    let (mut rig, _) = rig();
    rig.editor.add_table(new_table("users"));
    let doc = rig.editor.document();
    assert_eq!(doc.dbml_source, DbmlSource::Diagram);
    assert!(doc.dbml_text.contains("users"));
}

#[test]
fn a_change_keeps_the_dbml_draft_of_the_user() {
    let (mut rig, _) = rig();
    rig.editor
        .set_dbml_text("user draft DBML — work in progress");
    assert_eq!(rig.editor.dbml_source(), DbmlSource::Editor);
    let id = rig.editor.add_table(new_table("orders"));
    let doc = rig.editor.document();
    assert_eq!(doc.tables[&id].name, "orders");
    assert_eq!(doc.dbml_text, "user draft DBML — work in progress");
    assert_eq!(doc.dbml_source, DbmlSource::Editor);
}

#[test]
fn applying_dbml_keeps_the_text_as_typed() {
    let (mut rig, _) = rig();
    let typed = "Table users {\n  id uuid [pk]\n}";
    rig.editor.set_dbml_text(typed);
    assert!(rig.editor.apply_dbml_now().table_count > 0);
    assert_eq!(rig.editor.document().dbml_text, typed);
}

#[test]
fn syncing_the_dbml_replaces_the_draft_with_the_diagrams_own() {
    let (mut rig, _) = rig();
    rig.editor.add_table(new_table("users"));
    rig.editor.set_dbml_text("user draft work in progress");
    assert_eq!(
        rig.editor.document().dbml_text,
        "user draft work in progress"
    );
    rig.editor.sync_dbml_from_diagram();
    assert!(rig.editor.document().dbml_text.contains("users"));
}

#[test]
fn an_exported_diagram_is_opened_as_a_new_unsaved_one() {
    let (mut rig, _) = rig();
    let exported = serde_json::to_value(users_schema()).unwrap();
    assert!(rig.editor.load_from_exported_json(&exported, "Imported"));
    let doc = rig.editor.document();
    assert_eq!(
        (doc.diagram_id.clone(), doc.diagram_name.as_str()),
        (None, "Imported")
    );
    assert_eq!(doc.table_order, ["t1"]);
}

#[test]
fn something_that_is_not_a_diagram_is_not_opened() {
    let (mut rig, _) = rig();
    rig.editor.add_table(new_table("users"));
    let before = rig.editor.document().clone();
    assert!(
        !rig.editor
            .load_from_exported_json(&serde_json::json!({ "garbage": true }), "X")
    );
    assert_eq!(rig.editor.document(), &before);
}

#[test]
fn an_opened_export_is_saved_under_a_fresh_id() {
    let (mut rig, memory) = rig();
    let exported = serde_json::to_value(users_schema()).unwrap();
    rig.editor.load_from_exported_json(&exported, "Imported");
    rig.editor.flush();
    assert_eq!(rig.editor.document().diagram_id.as_deref(), Some("id-1"));
    assert!(logic_diagram::DiagramStorage::load_diagram(&*memory, "id-1").is_some());
}

#[test]
fn an_import_with_no_table_changes_nothing_and_asks_for_no_save() {
    let (mut rig, _) = rig();
    let result = rig
        .editor
        .import_from_sql("not sql", logic_diagram::SqlDialect::Sqlite, false);
    assert_eq!(result.table_count, 0);
    assert_ne!(result.errors.len(), 0);
    assert!(!rig.editor.autosave_pending());
    let imported = rig
        .editor
        .import_from_json_schema(r#"{"definitions":{"A":{}}}"#, false);
    assert_eq!(imported.table_count, 1);
    assert!(rig.editor.autosave_pending());
}

#[test]
fn a_diagram_is_exported_by_the_editor() {
    let (mut rig, _) = rig();
    rig.editor.add_table(new_table("users"));
    assert_eq!(rig.editor.to_dbml(), "Table users {\n  id int [pk]\n}");
    assert_eq!(
        rig.editor.to_sql(logic_diagram::SqlDialect::Sqlite),
        "CREATE TABLE users (\n  id INTEGER NOT NULL,\n  PRIMARY KEY (id)\n);"
    );
    assert_eq!(
        rig.editor.to_mermaid(),
        "erDiagram\n  USERS {\n    int id PK\n  }"
    );
    assert_eq!(
        rig.editor.to_typescript(),
        "export type Users = {\n  id: number\n}"
    );
}
