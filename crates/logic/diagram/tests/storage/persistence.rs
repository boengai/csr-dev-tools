//! `codecs/persistence.spec.ts`.

use logic_diagram::{
    ColumnConstraint, ColumnType, DiagramSchema, Extra, FlowEdge, FlowNode, Position, RelationKind,
    SchemaRelationship, SchemaTable, TableColumn, deserialize_diagram, serialize_diagram,
    validate_diagram_schema,
};
use serde_json::{Value, json};

fn column(id: &str, name: &str, kind: ColumnType, key: bool, unique: bool) -> TableColumn {
    TableColumn {
        constraints: ColumnConstraint {
            is_primary_key: key,
            is_unique: unique,
            ..ColumnConstraint::default()
        },
        id: id.into(),
        name: name.into(),
        column_type: kind,
        extra: Extra::new(),
    }
}

fn sample_schema() -> DiagramSchema {
    let mut foreign = column("c3", "user_id", ColumnType::Int, false, false);
    foreign.constraints.is_foreign_key = true;
    DiagramSchema {
        relationships: vec![SchemaRelationship {
            id: "r1".into(),
            relation_type: RelationKind::OneToMany,
            source_column_id: "c1".into(),
            source_table_id: "t1".into(),
            target_column_id: "c3".into(),
            target_table_id: "t2".into(),
            extra: Extra::new(),
        }],
        tables: vec![
            SchemaTable {
                id: "t1".into(),
                name: "users".into(),
                columns: vec![
                    column("c1", "id", ColumnType::Serial, true, true),
                    column("c2", "email", ColumnType::Varchar, false, true),
                ],
                position: Position { x: 100.0, y: 200.0 },
                extra: Extra::new(),
            },
            SchemaTable {
                id: "t2".into(),
                name: "posts".into(),
                columns: vec![column("c4", "id", ColumnType::Serial, true, true), foreign],
                position: Position { x: 400.0, y: 200.0 },
                extra: Extra::new(),
            },
        ],
    }
}

fn node() -> FlowNode {
    FlowNode {
        id: "t1".into(),
        position: Position { x: 100.0, y: 200.0 },
        table_name: "users".into(),
        columns: vec![column("c1", "id", ColumnType::Serial, true, true)],
    }
}

fn edge(source_handle: &str) -> FlowEdge {
    FlowEdge {
        id: "e1".into(),
        source: "t1".into(),
        source_handle: source_handle.into(),
        target: "t2".into(),
        target_handle: "t2-c2-target".into(),
        relation_type: RelationKind::OneToMany,
        source_column_id: "t1-c1-source".into(),
        target_column_id: "t2-c2-target".into(),
    }
}

#[test]
fn nodes_and_edges_are_serialized_to_a_schema() {
    let schema = serialize_diagram(&[node()], &[]);
    assert_eq!(schema.tables.len(), 1);
    assert_eq!(schema.tables[0].name, "users");
    assert_eq!(schema.tables[0].position, Position { x: 100.0, y: 200.0 });
    assert_eq!(schema.tables[0].columns.len(), 1);
}

#[test]
fn an_edge_is_serialized_with_the_column_its_handle_names_and_a_blank_one_if_none() {
    let relation = |handle: &str| {
        serialize_diagram(&[node()], &[edge(handle)])
            .relationships
            .remove(0)
    };
    let named = relation("t1-c1-source");
    assert_eq!(
        (
            named.source_column_id.as_str(),
            named.source_table_id.as_str()
        ),
        ("c1", "t1")
    );
    assert_eq!(named.target_column_id, "");
    assert_eq!(relation("t1-other-source").source_column_id, "");
    assert_eq!(relation("t1-c1-target").source_column_id, "");
}

#[test]
fn a_serialized_diagram_has_no_callbacks_or_other_fields_of_a_node() {
    let json = serde_json::to_string(&serialize_diagram(&[node()], &[])).unwrap();
    assert!(!json.contains("function") && !json.contains("onAddColumn"));
}

#[test]
fn a_schema_is_deserialized_to_nodes_and_edges() {
    let flow = deserialize_diagram(&sample_schema());
    assert_eq!(flow.nodes.len(), 2);
    assert_eq!(
        (flow.nodes[0].id.as_str(), flow.nodes[0].table_name.as_str()),
        ("t1", "users")
    );
    assert_eq!(flow.nodes[0].position, Position { x: 100.0, y: 200.0 });
    assert_eq!(flow.edges.len(), 1);
    assert_eq!(
        (flow.edges[0].source.as_str(), flow.edges[0].target.as_str()),
        ("t1", "t2")
    );
}

#[test]
fn the_handle_ids_of_an_edge_are_made_again() {
    let flow = deserialize_diagram(&sample_schema());
    assert_eq!(flow.edges[0].source_handle, "t1-c1-source");
    assert_eq!(flow.edges[0].target_handle, "t2-c3-target");
    assert_eq!(flow.edges[0].source_column_id, "t1-c1-source");
}

#[test]
fn a_diagram_survives_serializing_and_deserializing() {
    let schema = serialize_diagram(&deserialize_diagram(&sample_schema()).nodes, &[]);
    assert_eq!(schema.tables, sample_schema().tables);
}

fn valid() -> Value {
    serde_json::to_value(sample_schema()).unwrap()
}

#[test]
fn a_valid_schema_is_valid_and_read() {
    assert_eq!(validate_diagram_schema(&valid()), Some(sample_schema()));
}

#[test]
fn what_is_not_a_schema_is_not_valid() {
    for data in [
        json!(null),
        json!("string"),
        json!({ "relationships": [] }),
        json!({ "tables": [] }),
        json!([]),
        json!(3),
    ] {
        assert_eq!(validate_diagram_schema(&data), None, "{data}");
    }
}

#[test]
fn a_table_without_an_id_is_not_valid() {
    let schema = json!({ "relationships": [], "tables": [{ "columns": [], "name": "test", "position": { "x": 0, "y": 0 } }] });
    assert_eq!(validate_diagram_schema(&schema), None);
}

#[test]
fn a_table_a_column_or_a_relationship_that_lacks_a_part_is_not_valid() {
    let without = |path: &[&str]| {
        let mut schema = valid();
        let (last, parents) = path.split_last().unwrap();
        let mut at = &mut schema;
        for key in parents {
            at = match key.parse::<usize>() {
                Ok(index) => &mut at[index],
                Err(_) => &mut at[*key],
            };
        }
        at.as_object_mut().unwrap().remove(*last);
        schema
    };
    for path in [
        &["tables", "0", "name"][..],
        &["tables", "0", "position"],
        &["tables", "0", "columns"],
        &["tables", "0", "columns", "0", "id"],
        &["tables", "0", "columns", "0", "name"],
        &["tables", "0", "columns", "0", "type"],
        &["tables", "0", "columns", "0", "constraints"],
        &["relationships", "0", "id"],
        &["relationships", "0", "relationType"],
        &["relationships", "0", "sourceTableId"],
        &["relationships", "0", "targetColumnId"],
    ] {
        assert_eq!(validate_diagram_schema(&without(path)), None, "{path:?}");
    }
    let mut position = valid();
    position["tables"][0]["position"]["x"] = json!("1");
    assert_eq!(validate_diagram_schema(&position), None);
}

#[test]
fn a_relationship_to_a_table_that_is_not_there_is_not_valid() {
    let mut schema = valid();
    schema["relationships"][0]["sourceTableId"] = json!("nonexistent");
    assert_eq!(validate_diagram_schema(&schema), None);
}

#[test]
fn a_relationship_to_a_column_that_is_not_there_is_not_valid() {
    let mut schema = valid();
    schema["relationships"][0]["sourceColumnId"] = json!("nonexistent_col");
    assert_eq!(validate_diagram_schema(&schema), None);
    let mut schema = valid();
    schema["relationships"][0]["targetColumnId"] = json!("c1");
    assert_eq!(validate_diagram_schema(&schema), None);
}

#[test]
fn a_table_listed_twice_has_the_columns_of_the_last() {
    let mut schema = valid();
    schema["tables"].as_array_mut().unwrap().push(
        json!({ "id": "t2", "name": "again", "position": { "x": 0, "y": 0 }, "columns": [] }),
    );
    assert_eq!(validate_diagram_schema(&schema), None);
}

#[test]
fn a_column_type_and_a_relation_kind_that_are_not_known_are_kept() {
    let mut schema = valid();
    schema["tables"][0]["columns"][0]["type"] = json!("CHAR");
    schema["relationships"][0]["relationType"] = json!("weird");
    let read = validate_diagram_schema(&schema).unwrap();
    assert_eq!(
        read.tables[0].columns[0].column_type,
        ColumnType::Other("CHAR".into())
    );
    assert_eq!(
        read.relationships[0].relation_type,
        RelationKind::Other("weird".into())
    );
}
