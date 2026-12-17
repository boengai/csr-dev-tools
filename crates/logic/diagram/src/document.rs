//! The editor's document (`main`'s `src/types/diagram/document.ts`).

use std::collections::BTreeMap;

use crate::schema::{
    ColumnId, DiagramSchema, Extra, Position, RelationId, RelationKind, TableColumn, TableId,
};

/// A column of a table, as a relation names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnRef {
    pub table_id: TableId,
    pub column_id: ColumnId,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EditorTable {
    pub id: TableId,
    pub name: String,
    pub columns: Vec<TableColumn>,
    pub position: Position,
    /// Fields the stored table has that the types do not name.
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorRelation {
    pub id: RelationId,
    pub source: ColumnRef,
    pub target: ColumnRef,
    pub kind: RelationKind,
    /// Fields the stored relationship has that the types do not name. Not a
    /// stored `source`, `target` or `kind`: those are this type's own names.
    pub extra: Extra,
}

/// A line of DBML or SQL that could not be read, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbmlError {
    pub line: u32,
    pub message: String,
}

/// What an import or "apply DBML" read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportResult {
    pub table_count: usize,
    pub errors: Vec<DbmlError>,
}

/// Whether the DBML text is the diagram's own, regenerated on each change, or
/// the user's draft, kept as typed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DbmlSource {
    #[default]
    Diagram,
    Editor,
}

/// The tables and relations are kept by id, and `table_order` and
/// `relation_order` are the order they are drawn, listed and saved in.
#[derive(Clone, Debug, PartialEq)]
pub struct DiagramDocument {
    pub diagram_id: Option<String>,
    pub diagram_name: String,
    pub tables: BTreeMap<TableId, EditorTable>,
    pub table_order: Vec<TableId>,
    pub relations: BTreeMap<RelationId, EditorRelation>,
    pub relation_order: Vec<RelationId>,
    pub dbml_text: String,
    pub dbml_source: DbmlSource,
    pub dbml_errors: Vec<DbmlError>,
}

/// A new, unsaved diagram's name.
pub const DEFAULT_DIAGRAM_NAME: &str = "Untitled Diagram";

impl Default for DiagramDocument {
    /// `createInitialDocument`: empty, unsaved and named "Untitled Diagram".
    fn default() -> Self {
        Self {
            diagram_id: None,
            diagram_name: DEFAULT_DIAGRAM_NAME.to_owned(),
            tables: BTreeMap::new(),
            table_order: Vec::new(),
            relations: BTreeMap::new(),
            relation_order: Vec::new(),
            dbml_text: String::new(),
            dbml_source: DbmlSource::Diagram,
            dbml_errors: Vec::new(),
        }
    }
}

impl DiagramDocument {
    /// `documentToSchema`: the diagram as it is saved, in order. An id that
    /// names nothing is left out.
    pub fn to_schema(&self) -> DiagramSchema {
        use crate::schema::{SchemaRelationship, SchemaTable};
        let tables = self.table_order.iter().filter_map(|id| self.tables.get(id));
        let relations = self
            .relation_order
            .iter()
            .filter_map(|id| self.relations.get(id));
        DiagramSchema {
            tables: tables
                .map(|table| SchemaTable {
                    id: table.id.clone(),
                    name: table.name.clone(),
                    columns: table.columns.clone(),
                    position: table.position,
                    extra: table.extra.clone(),
                })
                .collect(),
            relationships: relations
                .map(|relation| SchemaRelationship {
                    id: relation.id.clone(),
                    relation_type: relation.kind.clone(),
                    source_column_id: relation.source.column_id.clone(),
                    source_table_id: relation.source.table_id.clone(),
                    target_column_id: relation.target.column_id.clone(),
                    target_table_id: relation.target.table_id.clone(),
                    extra: relation.extra.clone(),
                })
                .collect(),
        }
    }
}
