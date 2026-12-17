//! DB Diagram's domain, pure Rust (ADR-0039 §4, ADR-0035 §5). It is `main`'s
//! `src/diagram/` and the schema types of `src/types/diagram/`, with its import
//! and export codecs behind [`Codecs`] ([`DiagramCodecs`]).
//!
//! - **The document and what is done to it:** [`DiagramDocument`], the
//!   [`operations`], [`DiagramEditor`], id minting, the layout grid and the
//!   projection the canvas draws.
//! - **The canvas:** [`geometry`] is its arithmetic and [`canvas`] is what it
//!   does with its input. [`export_json`], [`file_stem`] and [`relative_time`]
//!   are what the rest of the Tool writes and reads.
//! - **Saving:** [`DiagramStorage`] and the store that keeps every diagram in
//!   one `localStorage` value, read item by item (ADR-0032 decisions 4 and 7).
//!   Only a [`TextStore`] touches the browser, and it is an adapter.
//!
//! There is no timer and no clock here. The editor's autosave is due after a
//! change, and the caller runs the debounce.

pub mod canvas;
mod codecs;
mod defaults;
mod document;
mod editor;
mod fields;
mod files;
pub mod geometry;
mod json;
mod layout;
mod minters;
pub mod operations;
mod persistence;
mod projections;
mod restore;
mod schema;
mod storage;
mod time;

pub use codecs::dbml::{generate_dbml, parse_dbml};
pub use codecs::json_schema::{JsonSchemaError, parse_json_schema};
pub use codecs::mermaid::generate_mermaid;
pub use codecs::sql::{
    generate_create_table, generate_foreign_keys, generate_sql, map_column_type, parse_sql_ddl,
};
pub use codecs::typescript::generate_typescript;
pub use codecs::{Codecs, DiagramCodecs, ParseResult};
pub use defaults::default_column;
pub use document::{
    ColumnRef, DEFAULT_DIAGRAM_NAME, DbmlError, DbmlSource, DiagramDocument, EditorRelation,
    EditorTable, ImportResult,
};
pub use editor::{AUTOSAVE_MS, DiagramEditor, EditorParts, Subscription};
pub use files::{export_json, file_stem, imported_name};
pub use json::{parse_text, replace_lone_surrogates};
pub use layout::grid_positions;
pub use minters::{IdMinters, SequentialMinters, TimestampMinters, base36, diagram_id};
pub use persistence::{deserialize_diagram, serialize_diagram, validate_diagram_schema};
pub use projections::{
    FlowEdge, FlowNode, FlowProjection, HandleKind, column_handle_id, document_to_flow,
    parse_column_handle_id,
};
pub use restore::{restore_index, restore_schema};
pub use schema::{
    ColumnConstraint, ColumnId, ColumnType, DiagramIndexEntry, DiagramSchema, Extra, Position,
    RelationId, RelationKind, SchemaRelationship, SchemaTable, SqlDialect, StorageFailure,
    StorageStatus, TableColumn, TableId,
};
pub use storage::{
    BACKUP_KEY, DiagramStorage, MemoryStorage, MemoryTextStore, STORAGE_KEY, StoredDiagrams,
    TextStore,
};
pub use time::{iso_time, parse_iso, relative_time};
