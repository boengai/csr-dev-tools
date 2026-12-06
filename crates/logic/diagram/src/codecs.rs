//! The import and export codecs: SQL, DBML, JSON Schema, TypeScript and Mermaid
//! (`src/diagram/codecs/`). The editor and the operations call them through the
//! [`Codecs`] trait, which [`DiagramCodecs`] implements with these.

pub(crate) mod dbml;
pub(crate) mod json_schema;
pub(crate) mod mermaid;
pub(crate) mod sql;
pub(crate) mod text;
pub(crate) mod typescript;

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

/// The codecs of this crate, which are `main`'s.
#[derive(Clone, Copy, Debug, Default)]
pub struct DiagramCodecs;

impl Codecs for DiagramCodecs {
    fn generate_dbml(&self, schema: &DiagramSchema) -> String {
        dbml::generate_dbml(schema)
    }

    fn parse_dbml(&self, text: &str, minters: &mut dyn IdMinters) -> ParseResult {
        dbml::parse_dbml(text, minters)
    }

    fn generate_sql(&self, schema: &DiagramSchema, dialect: SqlDialect) -> String {
        sql::generate_sql(schema, dialect)
    }

    fn parse_sql(
        &self,
        text: &str,
        dialect: SqlDialect,
        minters: &mut dyn IdMinters,
    ) -> ParseResult {
        sql::parse_sql_ddl(text, dialect, minters)
    }

    fn generate_mermaid(&self, schema: &DiagramSchema) -> String {
        mermaid::generate_mermaid(schema)
    }

    fn generate_typescript(&self, schema: &DiagramSchema) -> String {
        typescript::generate_typescript(schema)
    }

    /// What `main`'s `importFromJsonSchema` makes of a throw: no tables and the
    /// one error `Invalid JSON: <message>` on line 0.
    fn parse_json_schema(&self, schema: &Value, minters: &mut dyn IdMinters) -> ParseResult {
        json_schema::parse_json_schema(schema, minters).unwrap_or_else(|thrown| ParseResult {
            errors: vec![DbmlError {
                line: 0,
                message: format!("Invalid JSON: {thrown}"),
            }],
            ..ParseResult::default()
        })
    }
}
