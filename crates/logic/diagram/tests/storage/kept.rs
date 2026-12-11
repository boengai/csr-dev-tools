//! `codecs/storage.spec.ts` → "partly damaged store", continued: what the
//! reading keeps of items that are damaged, and what it never invents.

use logic_diagram::{
    DiagramIndexEntry, DiagramStorage, Extra, Position, RelationKind, SchemaRelationship,
};
use serde_json::{Value, json};

use crate::damaged::{column_of, load, table_of};
use crate::rig::rig_seeded;

#[test]
fn a_constraint_that_is_not_stored_is_not_set() {
    let column = json!({ "constraints": { "isPrimaryKey": true }, "id": "c1", "name": "id", "type": "SERIAL" });
    let schema = load(&json!({ "tables": [table_of("t1", &[column])] }));
    let flags = &schema.tables[0].columns[0].constraints;
    assert_eq!(
        (
            flags.is_foreign_key,
            flags.is_nullable,
            flags.is_primary_key,
            flags.is_unique
        ),
        (false, false, true, false)
    );
}

#[test]
fn fields_of_a_column_and_its_constraints_that_are_not_known_are_kept() {
    let column = json!({ "constraints": { "isUnique": true, "note": [1] }, "id": "c1", "name": "id", "type": "INT", "comment": "x" });
    let schema = load(&json!({ "tables": [table_of("t1", &[column])] }));
    let kept = &schema.tables[0].columns[0];
    assert_eq!(kept.extra.get("comment"), Some(&json!("x")));
    assert_eq!(kept.constraints.extra.get("note"), Some(&json!([1])));
    let saved = serde_json::to_value(kept).unwrap();
    assert_eq!(saved["comment"], json!("x"));
    assert_eq!(saved["constraints"]["note"], json!([1]));
}

#[test]
fn an_item_with_no_id_never_gets_the_id_of_another_item() {
    let schema = load(&json!({
        "relationships": [
            { "sourceColumnId": "c_0", "sourceTableId": "t_0", "targetColumnId": "c_1", "targetTableId": "t_0" },
            { "id": "r_0", "sourceColumnId": "c_0", "sourceTableId": "t_0", "targetColumnId": "c_1", "targetTableId": "t_0" },
        ],
        "tables": [
            { "name": "users" },
            table_of("t_0", &[
                json!({ "name": "email" }),
                column_of("c_0", "id"),
                column_of("c_1", "age"),
                column_of("c_0_", "x"),
                json!({ "name": "phone" }),
            ]),
        ],
    }));
    let [users, orders] = &schema.tables[..] else {
        panic!("two tables")
    };
    assert_eq!(users.name, "users");
    assert_ne!(users.id, "t_0");
    assert_eq!((orders.id.as_str(), orders.name.as_str()), ("t_0", "t_0"));
    let columns: std::collections::BTreeSet<&str> =
        orders.columns.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(columns.len(), 5);
    let relations: std::collections::BTreeSet<&str> =
        schema.relationships.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(relations.len(), 2);
}

#[test]
fn a_relationship_to_a_table_and_a_column_with_a_blank_id_is_kept() {
    let link = json!({ "id": "r", "relationType": "1:N", "sourceColumnId": "", "sourceTableId": "", "targetColumnId": "c2", "targetTableId": "t2" });
    let schema = load(&json!({
        "relationships": [link],
        "tables": [table_of("", &[column_of("", "id")]), table_of("t2", &[column_of("c2", "user_id")])],
    }));
    assert_eq!(
        schema.relationships,
        [SchemaRelationship {
            id: "r".into(),
            relation_type: RelationKind::OneToMany,
            source_column_id: String::new(),
            source_table_id: String::new(),
            target_column_id: "c2".into(),
            target_table_id: "t2".into(),
            extra: Extra::new(),
        }]
    );
}

#[test]
fn a_relationship_whose_column_is_gone_is_kept_and_one_whose_table_is_gone_is_dropped() {
    let link = json!({ "id": "good", "relationType": "1:N", "sourceColumnId": "c1", "sourceTableId": "t1", "targetColumnId": "c2", "targetTableId": "t2" });
    let with = |id: &str, field: &str, value: Value| {
        let mut changed = link.clone();
        changed["id"] = json!(id);
        changed[field] = value;
        changed
    };
    let schema = load(&json!({
        "relationships": [
            with("no-column", "sourceColumnId", json!("")),
            with("no-source", "sourceTableId", json!("gone")),
            link,
            with("no-target", "targetTableId", json!(7)),
        ],
        "tables": [table_of("t1", &[column_of("c1", "id")]), table_of("t2", &[column_of("c2", "user_id")])],
    }));
    let ids: Vec<&str> = schema.relationships.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["no-column", "good"]);
}

#[test]
fn a_table_with_a_coordinate_that_is_not_a_number_is_at_zero_on_that_axis() {
    let mut table = table_of("t1", &[]);
    table["position"] = json!({ "x": "left", "y": 5 });
    assert_eq!(
        load(&json!({ "tables": [table] })).tables[0].position,
        Position { x: 0.0, y: 5.0 }
    );
    let mut table = table_of("t1", &[]);
    table["position"] = json!([1, 2]);
    assert_eq!(
        load(&json!({ "tables": [table] })).tables[0].position,
        Position::default()
    );
}

#[test]
fn what_the_index_entries_hold_that_is_not_the_right_kind_takes_the_default() {
    let rig = rig_seeded(&json!({
        "diagrams": {},
        "index": [{ "id": "a", "name": 1, "tableCount": "3", "createdAt": 5, "updatedAt": null },
                  { "id": "b", "tableCount": -1 }, { "id": "c", "tableCount": 2.5 },
                  { "id": "d", "tableCount": 4_294_967_296_u64 }, { "id": "e", "tableCount": 7.0 }, [], "x"],
    }));
    let counts: Vec<(String, u32)> = rig
        .storage
        .load_index()
        .into_iter()
        .map(|e| (e.id, e.table_count))
        .collect();
    let counts: Vec<(&str, u32)> = counts.iter().map(|(id, n)| (id.as_str(), *n)).collect();
    assert_eq!(counts, [("a", 0), ("b", 0), ("c", 0), ("d", 0), ("e", 7)]);
    let first: DiagramIndexEntry = rig.storage.load_index().remove(0);
    assert_eq!(
        (first.name.as_str(), first.created_at.as_str()),
        ("Untitled Diagram", "1970-01-01T00:00:00.000Z")
    );
}
