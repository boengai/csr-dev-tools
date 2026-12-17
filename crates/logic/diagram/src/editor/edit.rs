//! The changes a user makes: tables, columns, relations, names, DBML and
//! imports. Each one is a change of the document and a save due, and, but for
//! the names and the DBML text, it regenerates the DBML.

use serde_json::Value;

use super::DiagramEditor;
use crate::document::{DiagramDocument, ImportResult};
use crate::operations::columns::{self, ColumnPatch};
use crate::operations::dbml::{apply_dbml, set_dbml_text, sync_dbml_from_document};
use crate::operations::export;
use crate::operations::import::{self, Imported};
use crate::operations::lifecycle::{schema_to_document, set_diagram_name};
use crate::operations::relations::{self, NewRelation, RelationPatch};
use crate::operations::tables::{self, NewTable};
use crate::persistence::validate_diagram_schema;
use crate::schema::{ColumnId, Position, RelationId, SqlDialect, TableColumn, TableId};

impl DiagramEditor {
    pub fn add_table(&mut self, input: NewTable) -> TableId {
        let (next, id) = tables::add_table(&self.document, input, &mut *self.parts.minters);
        self.commit_structural(Some(next));
        id
    }

    pub fn rename_table(&mut self, id: &str, name: &str) {
        self.commit_structural(tables::rename_table(&self.document, id, name));
    }

    pub fn move_table(&mut self, id: &str, position: Position) {
        self.commit_structural(tables::move_table(&self.document, id, position));
    }

    pub fn delete_table(&mut self, id: &str) {
        self.commit_structural(tables::delete_table(&self.document, id));
    }

    /// The id of the column added, or `None` for a table that is not there.
    pub fn add_column(&mut self, table_id: &str, column: TableColumn) -> Option<ColumnId> {
        let (next, id) =
            columns::add_column(&self.document, table_id, column, &mut *self.parts.minters)?;
        self.commit_structural(Some(next));
        Some(id)
    }

    pub fn update_column(&mut self, table_id: &str, column_id: &str, patch: ColumnPatch) {
        self.commit_structural(columns::update_column(
            &self.document,
            table_id,
            column_id,
            patch,
        ));
    }

    pub fn delete_column(&mut self, table_id: &str, column_id: &str) {
        self.commit_structural(columns::delete_column(&self.document, table_id, column_id));
    }

    /// The id of the relation added, or `None` if a column is not there.
    pub fn add_relation(&mut self, input: NewRelation) -> Option<RelationId> {
        let (next, id) = relations::add_relation(&self.document, input, &mut *self.parts.minters)?;
        self.commit_structural(Some(next));
        Some(id)
    }

    pub fn update_relation(&mut self, id: &str, patch: RelationPatch) {
        self.commit_structural(relations::update_relation(&self.document, id, patch));
    }

    pub fn delete_relation(&mut self, id: &str) {
        self.commit_structural(relations::delete_relation(&self.document, id));
    }

    pub fn to_dbml(&self) -> String {
        export::to_dbml(&self.document, &*self.parts.codecs)
    }

    pub fn to_sql(&self, dialect: SqlDialect) -> String {
        export::to_sql(&self.document, dialect, &*self.parts.codecs)
    }

    pub fn to_mermaid(&self) -> String {
        export::to_mermaid(&self.document, &*self.parts.codecs)
    }

    pub fn to_typescript(&self) -> String {
        export::to_typescript(&self.document, &*self.parts.codecs)
    }

    pub fn set_diagram_name(&mut self, name: &str) {
        self.commit(set_diagram_name(&self.document, name));
    }

    /// The DBML text as typed, which is the user's draft from now on.
    pub fn set_dbml_text(&mut self, text: &str) {
        self.commit(set_dbml_text(&self.document, text));
    }

    /// The DBML text, replaced by the diagram's own, whatever the draft was.
    pub fn sync_dbml_from_diagram(&mut self) {
        let dbml = self.to_dbml();
        self.commit(sync_dbml_from_document(&self.document, &dbml));
    }

    /// Opens an exported diagram as a new, unsaved one named `name`, after
    /// saving what is not saved of the open one. `false`, and no change and
    /// no save, if `parsed` is not a diagram.
    pub fn load_from_exported_json(&mut self, parsed: &Value, name: &str) -> bool {
        let Some(schema) = validate_diagram_schema(parsed) else {
            return false;
        };
        self.save_before_replace();
        let base = DiagramDocument {
            diagram_name: name.to_owned(),
            ..DiagramDocument::default()
        };
        self.commit(schema_to_document(&schema, &base));
        true
    }

    /// Reads the DBML text into the diagram.
    pub fn apply_dbml_now(&mut self) -> ImportResult {
        let (next, result) = apply_dbml(
            &self.document,
            &*self.parts.codecs,
            &mut *self.parts.minters,
        );
        self.commit_structural(Some(next));
        result
    }

    pub fn import_from_sql(
        &mut self,
        text: &str,
        dialect: SqlDialect,
        merge: bool,
    ) -> ImportResult {
        let imported = import::import_from_sql(
            &self.document,
            text,
            dialect,
            &*self.parts.codecs,
            &mut *self.parts.minters,
            merge,
        );
        self.land(imported)
    }

    pub fn import_from_json_schema(&mut self, text: &str, merge: bool) -> ImportResult {
        let imported = import::import_from_json_schema(
            &self.document,
            text,
            &*self.parts.codecs,
            &mut *self.parts.minters,
            merge,
        );
        self.land(imported)
    }

    fn land(&mut self, (next, result): Imported) -> ImportResult {
        self.commit_structural(next);
        result
    }

    pub const fn dbml_source(&self) -> crate::document::DbmlSource {
        self.document.dbml_source
    }
}
