use std::collections::BTreeMap;

use crate::document::{ColumnRef, DiagramDocument, EditorRelation, EditorTable};
use crate::schema::{DiagramSchema, SchemaRelationship, SchemaTable};

/// `setDiagramName`.
pub fn set_diagram_name(doc: &DiagramDocument, name: &str) -> DiagramDocument {
    DiagramDocument {
        diagram_name: name.to_owned(),
        ..doc.clone()
    }
}

fn table_of(table: &SchemaTable) -> EditorTable {
    EditorTable {
        id: table.id.clone(),
        name: table.name.clone(),
        columns: table.columns.clone(),
        position: table.position,
        extra: table.extra.clone(),
    }
}

/// The names a stored relationship's fields have on [`EditorRelation`]: a
/// stored field of one of these is not kept (`toEditorRelation`).
const RENAMED: [&str; 3] = ["kind", "source", "target"];

fn relation_of(relation: &SchemaRelationship) -> EditorRelation {
    EditorRelation {
        id: relation.id.clone(),
        source: ColumnRef {
            table_id: relation.source_table_id.clone(),
            column_id: relation.source_column_id.clone(),
        },
        target: ColumnRef {
            table_id: relation.target_table_id.clone(),
            column_id: relation.target_column_id.clone(),
        },
        kind: relation.relation_type.clone(),
        extra: relation
            .extra
            .iter()
            .filter(|(key, _)| !RENAMED.contains(&key.as_str()))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    }
}

/// `schemaToDocument`: `base` with its tables and relations replaced by the
/// schema's, in the schema's order. A second table with the same id replaces
/// the first, and the order lists the id twice, as it does in `main`.
pub fn schema_to_document(schema: &DiagramSchema, base: &DiagramDocument) -> DiagramDocument {
    let tables: BTreeMap<_, _> = schema
        .tables
        .iter()
        .map(|t| (t.id.clone(), table_of(t)))
        .collect();
    let relations: BTreeMap<_, _> = schema
        .relationships
        .iter()
        .map(|r| (r.id.clone(), relation_of(r)))
        .collect();
    DiagramDocument {
        tables,
        table_order: schema.tables.iter().map(|t| t.id.clone()).collect(),
        relations,
        relation_order: schema.relationships.iter().map(|r| r.id.clone()).collect(),
        ..base.clone()
    }
}

/// `mergeSchemaIntoDocument`: the schema's tables and relations added to
/// `base`'s. One whose id is already there replaces it in its place.
pub fn merge_schema_into_document(
    schema: &DiagramSchema,
    base: &DiagramDocument,
) -> DiagramDocument {
    let mut next = base.clone();
    for table in &schema.tables {
        if next
            .tables
            .insert(table.id.clone(), table_of(table))
            .is_none()
        {
            next.table_order.push(table.id.clone());
        }
    }
    for relation in &schema.relationships {
        let added = next
            .relations
            .insert(relation.id.clone(), relation_of(relation));
        if added.is_none() {
            next.relation_order.push(relation.id.clone());
        }
    }
    next
}
