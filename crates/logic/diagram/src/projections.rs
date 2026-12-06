//! A document as the canvas draws it (`src/diagram/projections.ts`): a node
//! for each table and an edge for each relation. The canvas types are our own,
//! where `main`'s are xyflow's `Node` and `Edge`.

use crate::document::{DiagramDocument, EditorRelation, EditorTable};
use crate::schema::{ColumnId, Position, RelationKind, TableColumn, TableId};

/// The side of a column row a handle is on: each row has a target handle on
/// the left and a source handle on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleKind {
    Source,
    Target,
}

impl HandleKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Target => "target",
        }
    }
}

/// A table on the canvas (a `tableNode`).
#[derive(Clone, Debug, PartialEq)]
pub struct FlowNode {
    pub id: TableId,
    pub position: Position,
    pub table_name: String,
    pub columns: Vec<TableColumn>,
}

/// A relation on the canvas (a `relationship` edge).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowEdge {
    pub id: String,
    pub source: TableId,
    pub source_handle: String,
    pub target: TableId,
    pub target_handle: String,
    pub relation_type: RelationKind,
    pub source_column_id: ColumnId,
    pub target_column_id: ColumnId,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlowProjection {
    pub nodes: Vec<FlowNode>,
    pub edges: Vec<FlowEdge>,
}

/// `columnHandleId`: `<table>-<column>-source` or `-target`.
pub fn column_handle_id(table_id: &str, column_id: &str, kind: HandleKind) -> String {
    format!("{table_id}-{column_id}-{}", kind.as_str())
}

/// `parseColumnHandleId`: the column a handle of `table_id` of that kind is
/// on, or `None` for the handle of another table or kind.
pub fn parse_column_handle_id(handle: &str, table_id: &str, kind: HandleKind) -> Option<String> {
    let column = handle
        .strip_prefix(table_id)?
        .strip_prefix('-')?
        .strip_suffix(kind.as_str())?
        .strip_suffix('-')?;
    (!column.is_empty()).then(|| column.to_owned())
}

fn node_of(table: &EditorTable) -> FlowNode {
    FlowNode {
        id: table.id.clone(),
        position: table.position,
        table_name: table.name.clone(),
        columns: table.columns.clone(),
    }
}

fn edge_of(relation: &EditorRelation) -> FlowEdge {
    let (source, target) = (&relation.source, &relation.target);
    FlowEdge {
        id: relation.id.clone(),
        source: source.table_id.clone(),
        source_handle: column_handle_id(&source.table_id, &source.column_id, HandleKind::Source),
        target: target.table_id.clone(),
        target_handle: column_handle_id(&target.table_id, &target.column_id, HandleKind::Target),
        relation_type: relation.kind.clone(),
        source_column_id: source.column_id.clone(),
        target_column_id: target.column_id.clone(),
    }
}

/// `documentToFlow`: the nodes and edges in the document's order. An id in
/// the order that names nothing is left out.
pub fn document_to_flow(doc: &DiagramDocument) -> FlowProjection {
    FlowProjection {
        nodes: doc
            .table_order
            .iter()
            .filter_map(|id| doc.tables.get(id))
            .map(node_of)
            .collect(),
        edges: doc
            .relation_order
            .iter()
            .filter_map(|id| doc.relations.get(id))
            .map(edge_of)
            .collect(),
    }
}
