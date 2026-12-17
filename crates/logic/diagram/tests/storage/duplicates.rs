//! `restore.spec.ts` › "`restoreSchema` with duplicate ids" (#835): items of
//! one list that share an id are all kept, the first with the id and the
//! later ones with an id nothing else in the diagram holds or names.

use std::collections::BTreeSet;

use logic_diagram::{DiagramSchema, SchemaTable, restore_schema};
use serde_json::{Value, json};

fn col(id: &str, name: &str) -> Value {
    json!({ "id": id, "name": name, "type": "INT" })
}

fn table(id: &str, name: &str, columns: &[Value]) -> Value {
    json!({ "columns": columns, "id": id, "name": name, "position": { "x": 0, "y": 0 } })
}

fn rel(id: &str, source: &str, target: &str, source_column: &str, target_column: &str) -> Value {
    json!({
        "id": id,
        "relationType": "1:N",
        "sourceColumnId": source_column,
        "sourceTableId": source,
        "targetColumnId": target_column,
        "targetTableId": target
    })
}

fn restore(relationships: &[Value], tables: &[Value]) -> DiagramSchema {
    let stored = json!({ "relationships": relationships, "tables": tables });
    restore_schema(stored.as_object().expect("an object"))
}

fn unique<'a>(ids: impl IntoIterator<Item = &'a str>) -> bool {
    let all: Vec<&str> = ids.into_iter().collect();
    all.iter().collect::<BTreeSet<_>>().len() == all.len()
}

fn table_ids(tables: &[SchemaTable]) -> Vec<&str> {
    tables.iter().map(|t| t.id.as_str()).collect()
}

#[test]
fn both_tables_are_kept_the_first_with_its_id_and_the_later_with_a_new_one() {
    let schema = restore(
        &[],
        &[table("t1", "first", &[]), table("t1", "second", &[])],
    );
    let names: Vec<_> = schema.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["first", "second"]);
    assert_eq!(schema.tables[0].id, "t1");
    assert!(unique(table_ids(&schema.tables)));
}

#[test]
fn a_relationship_naming_the_id_stays_with_the_first_table() {
    let schema = restore(
        &[rel("r1", "t1", "t2", "", "")],
        &[
            table("t1", "first", &[]),
            table("t1", "second", &[]),
            table("t2", "other", &[]),
        ],
    );
    assert_eq!(schema.tables.len(), 3);
    assert_eq!(schema.relationships[0].source_table_id, "t1");
    assert_eq!(schema.relationships[0].target_table_id, "t2");
    assert_eq!(schema.tables[0].name, "first");
}

#[test]
fn a_duplicate_does_not_get_an_id_a_later_item_holds() {
    let schema = restore(
        &[],
        &[
            table("a", "a", &[]),
            table("a", "dup", &[]),
            table("t_1", "later", &[]),
            table("t_1_", "later again", &[]),
        ],
    );
    assert_eq!(schema.tables.len(), 4);
    assert!(unique(table_ids(&schema.tables)));
    assert_eq!(schema.tables[2].id, "t_1");
    assert_eq!(schema.tables[3].id, "t_1_");
}

#[test]
fn each_later_duplicate_of_one_id_gets_its_own_new_id() {
    let tables: Vec<Value> = (0..4).map(|i| table("x", &i.to_string(), &[])).collect();
    let schema = restore(&[], &tables);
    assert!(unique(table_ids(&schema.tables)));
    assert_eq!(schema.tables[0].id, "x");
}

#[test]
fn relationships_with_one_id_are_kept_the_same_way() {
    let schema = restore(
        &[rel("r", "t1", "t2", "", ""), rel("r", "t2", "t1", "", "")],
        &[table("t1", "a", &[]), table("t2", "b", &[])],
    );
    assert_eq!(schema.relationships.len(), 2);
    assert_eq!(schema.relationships[0].id, "r");
    assert_eq!(schema.relationships[0].source_table_id, "t1");
    assert!(unique(schema.relationships.iter().map(|r| r.id.as_str())));
}

#[test]
fn columns_of_one_table_are_kept_and_a_relationship_keeps_the_first_column() {
    let schema = restore(
        &[rel("r1", "t1", "t2", "c1", "c1")],
        &[
            table("t1", "a", &[col("c1", "first"), col("c1", "second")]),
            table("t2", "b", &[]),
        ],
    );
    let columns = &schema.tables[0].columns;
    let names: Vec<_> = columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["first", "second"]);
    assert_eq!(columns[0].id, "c1");
    assert!(unique(columns.iter().map(|c| c.id.as_str())));
    assert_eq!(schema.relationships[0].source_column_id, "c1");
}

/// The relationship names `t_1`, which is gone: it is dropped, not moved to
/// the duplicate.
#[test]
fn a_duplicate_does_not_get_the_id_of_a_missing_table_a_relationship_names() {
    let schema = restore(
        &[rel("r1", "t_1", "p", "", "")],
        &[
            table("u", "users", &[]),
            table("u", "users again", &[]),
            table("p", "posts", &[]),
        ],
    );
    assert!(!table_ids(&schema.tables).contains(&"t_1"));
    assert_eq!(schema.relationships, []);
}

#[test]
fn a_duplicate_column_does_not_get_the_id_of_a_missing_column_a_relationship_names() {
    let schema = restore(
        &[rel("r1", "u", "p", "c_1", "")],
        &[
            table("u", "users", &[col("c1", "id"), col("c1", "again")]),
            table("p", "posts", &[]),
        ],
    );
    assert!(schema.tables[0].columns.iter().all(|c| c.id != "c_1"));
    assert_eq!(schema.relationships[0].source_column_id, "c_1");
    assert_eq!(schema.relationships[0].source_table_id, "u");
}

#[test]
fn a_relationship_moves_to_the_later_table_when_only_that_one_has_the_column() {
    let schema = restore(
        &[
            rel("r1", "p", "u", "c1", "c2"),
            rel("r2", "p", "u", "c1", "gone"),
        ],
        &[
            table("u", "first", &[]),
            table("u", "second", &[col("c2", "key")]),
            table("p", "posts", &[]),
        ],
    );
    assert_eq!(schema.relationships[0].source_table_id, "p");
    assert_eq!(schema.relationships[0].target_table_id, schema.tables[1].id);
    assert_ne!(schema.tables[1].id, "u");
    assert_eq!(schema.relationships[1].target_column_id, "gone");
    assert_eq!(schema.relationships[1].target_table_id, "u");
}

#[test]
fn a_table_whose_stored_id_is_not_text_is_kept_under_a_new_id() {
    let mut odd = table("t", "odd", &[]);
    odd["id"] = json!([["x"]]);
    let schema = restore(&[], &[odd, table("t1", "a", &[])]);
    let names: Vec<_> = schema.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["odd", "a"]);
    assert!(unique(table_ids(&schema.tables)));
}

#[test]
fn a_list_without_duplicates_is_as_it_was() {
    let schema = restore(
        &[rel("r1", "t1", "t2", "", "")],
        &[table("t1", "a", &[]), table("t2", "b", &[])],
    );
    assert_eq!(table_ids(&schema.tables), ["t1", "t2"]);
}

#[test]
fn a_large_list_of_one_repeated_id_is_restored_in_one_pass() {
    let tables: Vec<Value> = (0..20_000)
        .map(|i| table("same", &format!("n{i}"), &[]))
        .collect();
    let schema = restore(&[], &tables);
    assert_eq!(schema.tables.len(), 20_000);
    assert!(unique(table_ids(&schema.tables)));
}

#[test]
fn a_relationship_moves_its_source_end_to_the_later_table_too() {
    let schema = restore(
        &[rel("r1", "u", "p", "c2", "")],
        &[
            table("u", "first", &[]),
            table("u", "second", &[col("c2", "key")]),
            table("p", "posts", &[]),
        ],
    );
    assert_eq!(schema.relationships[0].source_table_id, schema.tables[1].id);
    assert_ne!(schema.tables[1].id, "u");
    assert_eq!(schema.relationships[0].target_table_id, "p");
}
