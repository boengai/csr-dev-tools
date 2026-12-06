//! A stand-in for the import and export codecs, which are the next part of this
//! crate (#245): each reads and writes the least that shows the editor and the
//! operations call it. It reads a `Table <name> {` line, a `CREATE TABLE <name>`
//! line or a definition of a JSON Schema as one table with an `id` column.

use logic_diagram::{
    Codecs, ColumnConstraint, ColumnType, DbmlError, DiagramSchema, Extra, IdMinters, ParseResult,
    Position, SchemaTable, SqlDialect, TableColumn,
};
use serde_json::Value;

pub(crate) struct FakeCodecs;

fn table(name: &str, minters: &mut dyn IdMinters) -> SchemaTable {
    let id_column = TableColumn {
        constraints: ColumnConstraint {
            is_primary_key: true,
            ..ColumnConstraint::default()
        },
        id: minters.column(),
        name: "id".to_owned(),
        column_type: ColumnType::Uuid,
        extra: Extra::new(),
    };
    SchemaTable {
        id: minters.table(),
        name: name.to_owned(),
        columns: vec![id_column],
        position: Position::default(),
    }
}

fn error(message: &str) -> ParseResult {
    ParseResult {
        errors: vec![DbmlError {
            line: 1,
            message: message.to_owned(),
        }],
        ..ParseResult::default()
    }
}

fn names_after(text: &str, opener: &str) -> Vec<String> {
    let after = |line: &str| {
        line.trim()
            .strip_prefix(opener)?
            .split_whitespace()
            .next()
            .map(str::to_owned)
    };
    text.lines().filter_map(after).collect()
}

fn read(names: &[String], minters: &mut dyn IdMinters, why: &str) -> ParseResult {
    if names.is_empty() {
        return error(why);
    }
    ParseResult {
        tables: names.iter().map(|name| table(name, minters)).collect(),
        ..ParseResult::default()
    }
}

impl Codecs for FakeCodecs {
    fn generate_dbml(&self, schema: &DiagramSchema) -> String {
        schema
            .tables
            .iter()
            .map(|t| ["Table ", &t.name, " {\n}\n"].concat())
            .collect()
    }

    /// A line that starts with `Oops` is one it could not read, beside the tables.
    fn parse_dbml(&self, text: &str, minters: &mut dyn IdMinters) -> ParseResult {
        let mut result = read(&names_after(text, "Table "), minters, "Expected a Table");
        if !result.tables.is_empty() {
            result.errors = text
                .lines()
                .enumerate()
                .filter(|(_, line)| line.trim().starts_with("Oops"))
                .map(|(at, line)| DbmlError {
                    line: u32::try_from(at + 1).unwrap_or(1),
                    message: line.trim().to_owned(),
                })
                .collect();
        }
        result
    }

    fn generate_sql(&self, schema: &DiagramSchema, dialect: SqlDialect) -> String {
        let tables = schema.tables.iter();
        tables
            .map(|t| ["CREATE TABLE ", &t.name, " (); -- ", dialect.as_str(), "\n"].concat())
            .collect()
    }

    fn parse_sql(&self, text: &str, _: SqlDialect, minters: &mut dyn IdMinters) -> ParseResult {
        read(
            &names_after(text, "CREATE TABLE "),
            minters,
            "No CREATE TABLE",
        )
    }

    fn generate_mermaid(&self, schema: &DiagramSchema) -> String {
        format!(
            "erDiagram\n{}",
            schema
                .tables
                .iter()
                .map(|t| ["  ", &t.name, "\n"].concat())
                .collect::<String>()
        )
    }

    fn generate_typescript(&self, schema: &DiagramSchema) -> String {
        schema
            .tables
            .iter()
            .map(|t| ["export type ", &t.name, " = {}\n"].concat())
            .collect()
    }

    fn parse_json_schema(&self, schema: &Value, minters: &mut dyn IdMinters) -> ParseResult {
        let definitions = schema.get("definitions").and_then(Value::as_object);
        let names = definitions.map_or_else(Vec::new, |d| d.keys().cloned().collect());
        read(&names, minters, "No definitions")
    }
}
