//! A diagram as the canvas holds it, as it is saved, and as an exported file
//! is checked (`src/diagram/codecs/persistence.ts`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::fields::{column_of, extra_of, text};
use crate::projections::{FlowEdge, FlowNode, FlowProjection, HandleKind, column_handle_id};
use crate::schema::{
    DiagramSchema, Extra, Position, RelationKind, SchemaRelationship, SchemaTable,
};

/// `serializeDiagram`: the nodes and edges as a schema. An edge whose handle
/// names none of its table's columns gets a blank column id.
pub fn serialize_diagram(nodes: &[FlowNode], edges: &[FlowEdge]) -> DiagramSchema {
    let tables = nodes
        .iter()
        .map(|node| SchemaTable {
            id: node.id.clone(),
            name: node.table_name.clone(),
            columns: node.columns.clone(),
            position: node.position,
            extra: Extra::new(),
        })
        .collect();
    let column_of_handle = |table: &str, handle: &str, kind: HandleKind| {
        let node = nodes.iter().find(|node| node.id == table)?;
        let column = node
            .columns
            .iter()
            .find(|column| column_handle_id(table, &column.id, kind) == handle)?;
        Some(column.id.clone())
    };
    let relationships = edges
        .iter()
        .map(|edge| SchemaRelationship {
            id: edge.id.clone(),
            relation_type: edge.relation_type.clone(),
            source_column_id: column_of_handle(
                &edge.source,
                &edge.source_handle,
                HandleKind::Source,
            )
            .unwrap_or_default(),
            source_table_id: edge.source.clone(),
            target_column_id: column_of_handle(
                &edge.target,
                &edge.target_handle,
                HandleKind::Target,
            )
            .unwrap_or_default(),
            target_table_id: edge.target.clone(),
            extra: Extra::new(),
        })
        .collect();
    DiagramSchema {
        tables,
        relationships,
    }
}

/// `deserializeDiagram`: a schema as nodes and edges. As in `main`, an edge's
/// column ids are the handle ids, not the column ids.
pub fn deserialize_diagram(schema: &DiagramSchema) -> FlowProjection {
    let nodes = schema
        .tables
        .iter()
        .map(|table| FlowNode {
            id: table.id.clone(),
            position: table.position,
            table_name: table.name.clone(),
            columns: table.columns.clone(),
        })
        .collect();
    let edges = schema
        .relationships
        .iter()
        .map(|relation| {
            let source = column_handle_id(
                &relation.source_table_id,
                &relation.source_column_id,
                HandleKind::Source,
            );
            let target = column_handle_id(
                &relation.target_table_id,
                &relation.target_column_id,
                HandleKind::Target,
            );
            FlowEdge {
                id: relation.id.clone(),
                source: relation.source_table_id.clone(),
                source_handle: source.clone(),
                target: relation.target_table_id.clone(),
                target_handle: target.clone(),
                relation_type: relation.relation_type.clone(),
                source_column_id: source,
                target_column_id: target,
            }
        })
        .collect();
    FlowProjection { nodes, edges }
}

fn string_of(object: &Map<String, Value>, key: &str) -> Option<String> {
    object.get(key)?.as_str().map(str::to_owned)
}

fn table_of(value: &Value) -> Option<SchemaTable> {
    let object = value.as_object()?;
    let id = string_of(object, "id")?;
    let name = string_of(object, "name")?;
    let position = object.get("position")?.as_object()?;
    let position = Position {
        x: position.get("x")?.as_f64()?,
        y: position.get("y")?.as_f64()?,
    };
    let columns = object.get("columns")?.as_array()?.iter().map(|column| {
        let column = column.as_object()?;
        let named = ["id", "name", "type"]
            .iter()
            .all(|key| column.get(*key).is_some_and(Value::is_string));
        let constraints = column.get("constraints")?;
        (named && (constraints.is_object() || constraints.is_array()))
            .then(|| column_of(column, text(column, "id", "")))
    });
    Some(SchemaTable {
        id,
        name,
        columns: columns.collect::<Option<Vec<_>>>()?,
        position,
        extra: extra_of(object, &["columns", "id", "name", "position"]),
    })
}

fn relationship_of(value: &Value) -> Option<SchemaRelationship> {
    let object = value.as_object()?;
    Some(SchemaRelationship {
        id: string_of(object, "id")?,
        relation_type: RelationKind::from_text(&string_of(object, "relationType")?),
        source_column_id: string_of(object, "sourceColumnId")?,
        source_table_id: string_of(object, "sourceTableId")?,
        target_column_id: string_of(object, "targetColumnId")?,
        target_table_id: string_of(object, "targetTableId")?,
        extra: extra_of(
            object,
            &[
                "id",
                "relationType",
                "sourceColumnId",
                "sourceTableId",
                "targetColumnId",
                "targetTableId",
            ],
        ),
    })
}

/// `validateDiagramSchema`, which also reads the schema it checked: `None`
/// unless every table and column has what it needs, and every relationship
/// names a table and a column that are there.
pub fn validate_diagram_schema(data: &Value) -> Option<DiagramSchema> {
    let object = data.as_object()?;
    let tables: Vec<SchemaTable> = object
        .get("tables")?
        .as_array()?
        .iter()
        .map(table_of)
        .collect::<Option<_>>()?;
    let relationships: Vec<SchemaRelationship> = object
        .get("relationships")?
        .as_array()?
        .iter()
        .map(relationship_of)
        .collect::<Option<_>>()?;
    // A table id listed twice keeps the columns of the last one.
    let columns: BTreeMap<&str, BTreeSet<&str>> = tables
        .iter()
        .map(|table| {
            (
                table.id.as_str(),
                table.columns.iter().map(|c| c.id.as_str()).collect(),
            )
        })
        .collect();
    let has =
        |table: &str, column: &str| columns.get(table).is_some_and(|ids| ids.contains(column));
    relationships
        .iter()
        .all(|r| {
            has(&r.source_table_id, &r.source_column_id)
                && has(&r.target_table_id, &r.target_column_id)
        })
        .then_some(DiagramSchema {
            tables,
            relationships,
        })
}
