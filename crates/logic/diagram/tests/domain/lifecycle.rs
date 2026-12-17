//! `operations/lifecycle.spec.ts`, `dbml.spec.ts`, `export.spec.ts` and
//! `import.spec.ts`.

use logic_diagram::operations::dbml::{apply_dbml, regenerate_dbml, set_dbml_text};
use logic_diagram::operations::export::{to_dbml, to_mermaid, to_sql, to_typescript};
use logic_diagram::operations::import::{import_from_json_schema, import_from_sql};
use logic_diagram::operations::lifecycle::{
    merge_schema_into_document, schema_to_document, set_diagram_name,
};
use logic_diagram::operations::tables::add_table;
use logic_diagram::{
    DbmlSource, DiagramCodecs, DiagramDocument, IdMinters, SequentialMinters, SqlDialect,
};

use crate::documents::{named, related_tables};

const SQL: &str = "CREATE TABLE users (id UUID);\nCREATE TABLE posts (id UUID);\n";
const JSON_SCHEMA: &str = r#"{"$schema":"http://json-schema.org/draft-07/schema#","definitions":{"User":{"type":"object"}}}"#;

#[test]
fn a_new_diagram_is_empty_and_has_the_default_name() {
    let doc = DiagramDocument::default();
    assert_eq!(doc.diagram_name, "Untitled Diagram");
    assert_eq!(doc.tables.len(), 0);
}

#[test]
fn a_diagram_is_named() {
    let doc = set_diagram_name(&DiagramDocument::default(), "My Schema");
    assert_eq!(doc.diagram_name, "My Schema");
}

#[test]
fn a_schema_round_trips_through_a_document_with_its_counts() {
    let schema = related_tables().to_schema();
    let round = schema_to_document(&schema, &DiagramDocument::default());
    assert_eq!((round.tables.len(), round.relations.len()), (2, 1));
    assert_eq!(round.to_schema(), schema);
}

#[test]
fn a_schema_replaces_the_tables_and_keeps_the_rest_of_the_document() {
    let base = DiagramDocument {
        diagram_id: Some("d".into()),
        diagram_name: "Kept".into(),
        dbml_text: "draft".into(),
        ..related_tables()
    };
    let (only, _) = add_table(
        &DiagramDocument::default(),
        named("only"),
        &mut SequentialMinters::default(),
    );
    let next = schema_to_document(&only.to_schema(), &base);
    assert_eq!(next.table_order, ["t_1"]);
    assert_eq!(next.relations.len(), 0);
    assert_eq!(
        (
            next.diagram_id.as_deref(),
            next.diagram_name.as_str(),
            next.dbml_text.as_str()
        ),
        (Some("d"), "Kept", "draft")
    );
}

#[test]
fn a_schema_merged_in_replaces_a_table_of_its_id_in_its_place_and_adds_the_others() {
    let base = related_tables();
    let mut schema = base.to_schema();
    schema.tables[0].name = "people".into();
    schema.tables.push(logic_diagram::SchemaTable {
        id: "t_9".into(),
        ..schema.tables[1].clone()
    });
    let next = merge_schema_into_document(&schema, &base);
    assert_eq!(next.table_order, ["t_1", "t_2", "t_9"]);
    assert_eq!(next.tables["t_1"].name, "people");
    assert_eq!(next.relation_order, ["r_1"]);
}

#[test]
fn dbml_text_is_stored_as_typed_and_becomes_the_users_draft() {
    let doc = set_dbml_text(&DiagramDocument::default(), "Table users { id uuid }");
    assert_eq!(doc.dbml_text, "Table users { id uuid }");
    assert_eq!(doc.dbml_source, DbmlSource::Editor);
}

#[test]
fn the_dbml_of_the_diagram_is_written_and_is_the_diagrams_own() {
    let (doc, _) = add_table(
        &DiagramDocument::default(),
        named("users"),
        &mut SequentialMinters::default(),
    );
    let doc = DiagramDocument {
        dbml_source: DbmlSource::Editor,
        ..doc
    };
    let next = regenerate_dbml(&doc, &DiagramCodecs);
    assert_eq!(next.dbml_source, DbmlSource::Diagram);
    assert!(next.dbml_text.contains("users"));
}

#[test]
fn a_diagram_with_no_tables_has_no_dbml() {
    let doc = DiagramDocument {
        dbml_text: "stale".into(),
        ..DiagramDocument::default()
    };
    assert_eq!(regenerate_dbml(&doc, &DiagramCodecs).dbml_text, "");
}

#[test]
fn applied_dbml_becomes_the_tables_and_stays_as_typed() {
    let typed = "Table users {\n  id uuid [pk]\n}";
    let doc = set_dbml_text(&DiagramDocument::default(), typed);
    let (next, result) = apply_dbml(&doc, &DiagramCodecs, &mut SequentialMinters::default());
    assert_eq!(result.table_count, 1);
    assert_eq!(next.tables.len(), result.table_count);
    assert_eq!(
        (next.dbml_text.as_str(), next.dbml_source),
        (typed, DbmlSource::Editor)
    );
}

#[test]
fn dbml_that_has_no_table_changes_only_the_errors() {
    let doc = set_dbml_text(&related_tables(), "not dbml");
    let (next, result) = apply_dbml(&doc, &DiagramCodecs, &mut SequentialMinters::default());
    assert_eq!(result.table_count, 0);
    assert_ne!(result.errors.len(), 0);
    assert_eq!(next.dbml_errors, result.errors);
    assert_eq!(next.table_order, doc.table_order);
}

#[test]
fn a_diagram_is_exported_by_each_codec() {
    let doc = related_tables();
    assert_eq!(
        to_dbml(&doc, &DiagramCodecs),
        "Table users {\n  id int [pk]\n}\n\nTable posts {\n  id int [pk]\n  user_id varchar [null]\n}\n\nRef: users.id < posts.user_id"
    );
    assert_eq!(
        to_sql(&doc, SqlDialect::Mysql, &DiagramCodecs),
        "CREATE TABLE users (\n  id INT NOT NULL,\n  PRIMARY KEY (id)\n) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;\n\nCREATE TABLE posts (\n  id INT NOT NULL,\n  user_id VARCHAR(255),\n  PRIMARY KEY (id)\n) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;\n\nALTER TABLE posts ADD CONSTRAINT fk_posts_user_id\n  FOREIGN KEY (user_id) REFERENCES users(id);"
    );
    assert_eq!(
        to_sql(&doc, SqlDialect::Postgresql, &DiagramCodecs),
        "CREATE TABLE users (\n  id INTEGER PRIMARY KEY NOT NULL\n);\n\nCREATE TABLE posts (\n  id INTEGER PRIMARY KEY NOT NULL,\n  user_id VARCHAR(255)\n);\n\nALTER TABLE posts ADD CONSTRAINT fk_posts_user_id\n  FOREIGN KEY (user_id) REFERENCES users(id);"
    );
    assert_eq!(
        to_mermaid(&doc, &DiagramCodecs),
        "erDiagram\n  USERS {\n    int id PK\n  }\n  POSTS {\n    int id PK\n    varchar user_id\n  }\n  USERS ||--o{ POSTS : \"has\""
    );
    assert_eq!(
        to_typescript(&doc, &DiagramCodecs),
        "export type Users = {\n  id: number\n}\n\nexport type Posts = {\n  id: number\n  userId: string | null\n}"
    );
}

#[test]
fn sql_that_is_read_replaces_the_tables() {
    let doc = DiagramDocument::default();
    let (next, result) = import_from_sql(
        &doc,
        SQL,
        SqlDialect::Postgresql,
        &DiagramCodecs,
        &mut SequentialMinters::default(),
        false,
    );
    assert_eq!(result.table_count, 2);
    assert_eq!(next.unwrap().tables.len(), 2);
}

#[test]
fn sql_that_is_merged_is_added_to_the_tables() {
    let mut minters = SequentialMinters::default();
    (0..2).for_each(|_| {
        minters.table();
    });
    let (next, _) = import_from_sql(
        &related_tables(),
        SQL,
        SqlDialect::Sqlite,
        &DiagramCodecs,
        &mut minters,
        true,
    );
    assert_eq!(next.unwrap().tables.len(), 4);
}

#[test]
fn sql_with_no_table_changes_nothing_and_says_why() {
    let doc = related_tables();
    let (next, result) = import_from_sql(
        &doc,
        "not sql",
        SqlDialect::Postgresql,
        &DiagramCodecs,
        &mut SequentialMinters::default(),
        false,
    );
    assert_eq!((next, result.table_count), (None, 0));
    assert_ne!(result.errors.len(), 0);
}

#[test]
fn a_json_schema_that_is_read_replaces_the_tables() {
    let (next, result) = import_from_json_schema(
        &DiagramDocument::default(),
        JSON_SCHEMA,
        &DiagramCodecs,
        &mut SequentialMinters::default(),
        false,
    );
    assert_eq!(result.table_count, 1);
    assert_eq!(next.unwrap().tables.len(), 1);
}

#[test]
fn text_that_is_not_json_changes_nothing_and_says_invalid_json() {
    let (next, result) = import_from_json_schema(
        &DiagramDocument::default(),
        "{ not valid json",
        &DiagramCodecs,
        &mut SequentialMinters::default(),
        true,
    );
    assert_eq!((next, result.table_count), (None, 0));
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].line, 0);
    assert!(result.errors[0].message.starts_with("Invalid JSON: "));
}
