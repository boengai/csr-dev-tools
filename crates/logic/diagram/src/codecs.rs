//! The seam of the import and export codecs: SQL, DBML, JSON Schema, TypeScript
//! and Mermaid (`src/diagram/codecs/`). They are not in this crate yet; the
//! editor and the operations call them through this trait, so that the crate
//! that adds them (#245) changes none of what is here.

pub(crate) mod dbml;
pub(crate) mod sql;
pub(crate) mod text;

use serde_json::Value;

use crate::document::DbmlError;
use crate::minters::IdMinters;
use crate::schema::{DiagramSchema, SchemaRelationship, SchemaTable, SqlDialect};

/// What a parser read: the tables and relations it made, and the lines it could
/// not read (`ParseResult`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParseResult {
    pub errors: Vec<DbmlError>,
    pub relationships: Vec<SchemaRelationship>,
    pub tables: Vec<SchemaTable>,
}

impl ParseResult {
    /// The tables and relations as a schema.
    pub fn schema(&self) -> DiagramSchema {
        DiagramSchema {
            tables: self.tables.clone(),
            relationships: self.relationships.clone(),
        }
    }
}

/// Every codec the editor calls. A parser takes the minters its ids come from.
pub trait Codecs {
    fn generate_dbml(&self, schema: &DiagramSchema) -> String;
    fn parse_dbml(&self, text: &str, minters: &mut dyn IdMinters) -> ParseResult;
    fn generate_sql(&self, schema: &DiagramSchema, dialect: SqlDialect) -> String;
    fn parse_sql(
        &self,
        text: &str,
        dialect: SqlDialect,
        minters: &mut dyn IdMinters,
    ) -> ParseResult;
    fn generate_mermaid(&self, schema: &DiagramSchema) -> String;
    fn generate_typescript(&self, schema: &DiagramSchema) -> String;
    /// `schema` is what `JSON.parse` made of the text, whatever it is.
    fn parse_json_schema(&self, schema: &Value, minters: &mut dyn IdMinters) -> ParseResult;
}
