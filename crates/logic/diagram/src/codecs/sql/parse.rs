//! SQL text as a schema (`parseSqlDdl`): each `CREATE TABLE` of it, and what the
//! rest of it says, as errors.

use std::collections::HashMap;

use super::columns::{Definition, ForeignKey, parse_definition};
use super::scan::{create_table_name, has_create_table};
use crate::codecs::ParseResult;
use crate::codecs::text::{prefix_units, trim};
use crate::document::DbmlError;
use crate::layout::grid_positions;
use crate::minters::IdMinters;
use crate::schema::{
    Extra, RelationKind, SchemaRelationship, SchemaTable, SqlDialect, TableColumn,
};

/// A table as it is read, before it has an id: its columns, the keys written in
/// it and the name.
struct ParsedTable {
    columns: Vec<TableColumn>,
    keys: Vec<ForeignKey>,
    name: String,
}

/// `stripComments`: `/* … */` first, then `-- …` to the end of its line. A
/// `/*` with no `*/` after it stays.
fn strip_comments(sql: &str) -> String {
    let mut without_blocks = String::new();
    let mut rest = sql;
    while let Some((before, after_open)) = rest.split_once("/*") {
        let Some((_, after_close)) = after_open.split_once("*/") else {
            break;
        };
        without_blocks.push_str(before);
        rest = after_close;
    }
    without_blocks.push_str(rest);

    let mut result = String::new();
    let mut rest = without_blocks.as_str();
    while let Some((before, after_dashes)) = rest.split_once("--") {
        result.push_str(before);
        rest = after_dashes
            .find('\n')
            .and_then(|at| after_dashes.get(at..))
            .unwrap_or_default();
    }
    result.push_str(rest);
    result
}

/// `splitColumnDefs`: the body cut at the commas that are outside every
/// parenthesis. A `)` with no `(` takes the count below zero, and no comma
/// after it is outside. An empty part stays, and an empty last one does not.
fn split_definitions(body: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0_i64;
    let mut start = 0;
    for (at, c) in body.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(trim(body.get(start..at).unwrap_or_default()));
                start = at + 1;
            }
            _ => {}
        }
    }
    let last = trim(body.get(start..).unwrap_or_default());
    if !last.is_empty() {
        parts.push(last);
    }
    parts
}

/// A column by its name in any case, the first of them.
fn column_named<'a>(columns: &'a mut [TableColumn], name: &str) -> Option<&'a mut TableColumn> {
    let lower = name.to_lowercase();
    columns.iter_mut().find(|c| c.name.to_lowercase() == lower)
}

/// `parseCreateTable`: the table of a statement, or none where it has no name
/// or no parentheses that enclose a body.
fn parse_create_table(statement: &str, minters: &mut dyn IdMinters) -> Option<ParsedTable> {
    let name = create_table_name(statement)?;
    let first = statement.find('(')?;
    let last = statement.rfind(')')?;
    let body = statement.get(first + 1..last)?;

    let mut table = ParsedTable {
        columns: Vec::new(),
        keys: Vec::new(),
        name: name.to_owned(),
    };
    let mut primary: Vec<String> = Vec::new();
    let mut unique: Vec<String> = Vec::new();
    for def in split_definitions(body) {
        match parse_definition(def, minters) {
            Definition::Column(column, key) => {
                table.columns.push(*column);
                table.keys.extend(key);
            }
            Definition::ForeignKey(key) => table.keys.push(key),
            Definition::PrimaryKey(name) => primary.push(name),
            Definition::Unique(name) => unique.push(name),
            Definition::Skipped => {}
        }
    }
    for name in primary.iter().filter(|name| !name.is_empty()) {
        if let Some(column) = column_named(&mut table.columns, name) {
            column.constraints.is_primary_key = true;
            column.constraints.is_nullable = false;
            column.constraints.is_unique = true;
        }
    }
    for name in unique.iter().filter(|name| !name.is_empty()) {
        if let Some(column) = column_named(&mut table.columns, name) {
            column.constraints.is_unique = true;
        }
    }
    Some(table)
}

/// The relations the keys make, and the columns they mark as keys. A key
/// names its tables and columns in any case; of tables with one name the last
/// is the one it points at. The relation is 1:1 where the column with the key is
/// unique.
fn build_relationships(
    parsed: &[ParsedTable],
    tables: &mut [SchemaTable],
    minters: &mut dyn IdMinters,
) -> Vec<SchemaRelationship> {
    let by_name: HashMap<String, usize> = tables
        .iter()
        .enumerate()
        .map(|(at, table)| (table.name.to_lowercase(), at))
        .collect();
    let position = |table: &SchemaTable, name: &str| {
        let lower = name.to_lowercase();
        table
            .columns
            .iter()
            .position(|c| c.name.to_lowercase() == lower)
    };
    let mut relationships = Vec::new();
    for (at, table) in parsed.iter().enumerate() {
        for key in &table.keys {
            let Some(&referenced) = by_name.get(&key.referenced_table.to_lowercase()) else {
                continue;
            };
            let target = tables.get(referenced).and_then(|t| {
                let column = t.columns.get(position(t, &key.referenced_column)?)?;
                Some((t.id.clone(), column.id.clone()))
            });
            let source = tables.get(at).and_then(|t| position(t, &key.source_column));
            let (Some((source_table_id, source_column_id)), Some(source)) = (target, source) else {
                continue;
            };
            let marked = tables.get_mut(at).and_then(|t| {
                let column = t.columns.get_mut(source)?;
                column.constraints.is_foreign_key = true;
                Some((
                    t.id.clone(),
                    column.id.clone(),
                    column.constraints.is_unique,
                ))
            });
            let Some((target_table_id, target_column_id, is_unique)) = marked else {
                continue;
            };
            relationships.push(SchemaRelationship {
                id: minters.relation(),
                relation_type: if is_unique {
                    RelationKind::OneToOne
                } else {
                    RelationKind::OneToMany
                },
                source_column_id,
                source_table_id,
                target_column_id,
                target_table_id,
                extra: Extra::new(),
            });
        }
    }
    relationships
}

/// The line an error is said on: where the statement first appears in the text,
/// as `indexOf` finds it (not always where this one is), by the line breaks
/// before it. `newlines` are the offsets of the breaks.
fn line_of(cleaned: &str, newlines: &[usize], statement: &str) -> u32 {
    let at = cleaned.find(statement).unwrap_or(0);
    // A statement never starts with a line break, so `at` is never one of the offsets.
    let before = newlines
        .binary_search(&at)
        .unwrap_or_else(|breaks_before| breaks_before);
    u32::try_from(before + 1).unwrap_or(u32::MAX)
}

/// `parseSqlDdl`: the tables of the `CREATE TABLE` statements of the text, laid
/// out in a grid, the relations their keys make, and an error for each
/// statement that is not one, or that has no table in it. The ids come from the
/// minters: the columns as they are read, then the tables, then the relations.
pub fn parse_sql_ddl(sql: &str, dialect: SqlDialect, minters: &mut dyn IdMinters) -> ParseResult {
    if trim(sql).is_empty() {
        return ParseResult::default();
    }
    let cleaned = strip_comments(sql);
    let tag = dialect.as_str();
    let newlines: Vec<usize> = cleaned.match_indices('\n').map(|(at, _)| at).collect();
    let mut parsed = Vec::new();
    let mut errors = Vec::new();
    for statement in cleaned.split(';').map(trim).filter(|s| !s.is_empty()) {
        let line = || line_of(&cleaned, &newlines, statement);
        if !has_create_table(statement) {
            let line = line();
            let head = prefix_units(statement, 60);
            let message = format!("[{tag}] Unsupported statement near line {line}: {head}...");
            errors.push(DbmlError { line, message });
        } else if let Some(table) = parse_create_table(statement, minters) {
            parsed.push(table);
        } else {
            let line = line();
            let message =
                format!("[{tag}] Failed to parse CREATE TABLE statement near line {line}");
            errors.push(DbmlError { line, message });
        }
    }

    let positions = grid_positions(parsed.len());
    let mut tables: Vec<SchemaTable> = parsed
        .iter()
        .zip(positions)
        .map(|(table, position)| SchemaTable {
            id: minters.table(),
            name: table.name.clone(),
            columns: table.columns.clone(),
            position,
            extra: Extra::new(),
        })
        .collect();
    let relationships = build_relationships(&parsed, &mut tables, minters);
    ParseResult {
        errors,
        relationships,
        tables,
    }
}
