//! DB Diagram's domain, pure Rust (ADR-0039 §4, ADR-0035 §5). It is `main`'s
//! `src/diagram/` and the schema types of `src/types/diagram/`, minus the
//! import and export codecs, which a later crate part adds behind [`Codecs`].
//!
//! - **The document and what is done to it:** [`DiagramDocument`], the
//!   [`operations`], id minting, the layout grid and the projection the canvas
//!   draws.
//!
//! The rest of the crate (saving, the editor, the canvas geometry) follows in
//! later parts. There is no timer and no clock here.

mod codecs;
mod defaults;
mod document;
mod json;
mod layout;
mod minters;
pub mod operations;
mod projections;
mod schema;

pub use codecs::{Codecs, ParseResult};
pub use defaults::default_column;
pub use document::{
    ColumnRef, DEFAULT_DIAGRAM_NAME, DbmlError, DbmlSource, DiagramDocument, EditorRelation,
    EditorTable, ImportResult,
};
pub use json::{parse_text, replace_lone_surrogates};
pub use layout::grid_positions;
pub use minters::{IdMinters, SequentialMinters, TimestampMinters, base36, diagram_id};
pub use projections::{
    FlowEdge, FlowNode, FlowProjection, HandleKind, column_handle_id, document_to_flow,
    parse_column_handle_id,
};
pub use schema::{
    ColumnConstraint, ColumnId, ColumnType, DiagramIndexEntry, DiagramSchema, Extra, Position,
    RelationId, RelationKind, SchemaRelationship, SchemaTable, SqlDialect, StorageFailure,
    StorageStatus, TableColumn, TableId,
};
