//! DBML text as a schema (`parseDbml`).

use std::collections::HashMap;

use super::column::{ParsedColumn, parse_column_line};
use super::scan::{after_ref_keyword, ref_line, table_header};
use crate::codecs::ParseResult;
use crate::codecs::text::trim;
use crate::document::DbmlError;
use crate::layout::grid_positions;
use crate::minters::IdMinters;
use crate::schema::{Extra, RelationKind, SchemaRelationship, SchemaTable, TableColumn};

struct ParsedTable {
    columns: Vec<ParsedColumn>,
    line: u32,
    name: String,
}

/// A `Ref:` line, with the side the `>` turned: the source is the "one" side.
struct ParsedRef {
    kind: RelationKind,
    line: u32,
    source: (String, String),
    target: (String, String),
}

/// `parseRefLine`: a `Ref: a.x < b.y` (`<`, `>`, `-` or `<>`), or none where it
/// does not read so.
fn parse_ref_line(after_colon: &str, line: u32) -> Option<ParsedRef> {
    let parts = ref_line(after_colon)?;
    let own = |(table, column): (&str, &str)| (table.to_owned(), column.to_owned());
    let (kind, reversed) = match parts.symbol {
        "-" => (RelationKind::OneToOne, false),
        "<" => (RelationKind::OneToMany, false),
        ">" => (RelationKind::OneToMany, true),
        _ => (RelationKind::ManyToMany, false),
    };
    let (source, target) = if reversed {
        (parts.right, parts.left)
    } else {
        (parts.left, parts.right)
    };
    Some(ParsedRef {
        kind,
        line,
        source: own(source),
        target: own(target),
    })
}

/// A table and its columns by name in any case, of columns with one name the first.
struct Named<'a> {
    columns: HashMap<String, &'a TableColumn>,
    table: &'a SchemaTable,
}

impl<'a> Named<'a> {
    fn new(table: &'a SchemaTable) -> Self {
        let mut columns = HashMap::new();
        for column in &table.columns {
            columns.entry(column.name.to_lowercase()).or_insert(column);
        }
        Self { columns, table }
    }

    fn column(&self, name: &str) -> Option<&'a TableColumn> {
        self.columns.get(&name.to_lowercase()).copied()
    }
}

/// The lines, read: the tables (an unclosed one included), the `Ref:` lines, and
/// what was wrong. A table header starts a table, and drops one that was
/// open. A line outside a table that is none of these is an error; one beside a
/// header that has no brace yet is not.
fn read_lines(
    text: &str,
    errors: &mut Vec<DbmlError>,
    minters: &mut dyn IdMinters,
) -> (Vec<ParsedTable>, Vec<ParsedRef>) {
    let mut tables = Vec::new();
    let mut refs = Vec::new();
    let mut current: Option<ParsedTable> = None;
    let mut open = false;
    for (index, line) in text.split('\n').enumerate() {
        let trimmed = trim(line);
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("--") {
            continue;
        }
        if let Some(name) = table_header(trimmed) {
            current = Some(ParsedTable {
                columns: Vec::new(),
                line: number,
                name: name.to_owned(),
            });
            open = trimmed.contains('{');
            continue;
        }
        if trimmed == "{" && current.is_some() && !open {
            open = true;
            continue;
        }
        if trimmed == "}" && open {
            tables.extend(current.take());
            open = false;
            continue;
        }
        if let Some(table) = current.as_mut().filter(|_| open) {
            table
                .columns
                .extend(parse_column_line(trimmed, number, errors, minters));
            continue;
        }
        if let Some(after_colon) = after_ref_keyword(trimmed) {
            if let Some(parsed) = parse_ref_line(after_colon, number) {
                refs.push(parsed);
            } else {
                let message = format!("Invalid Ref syntax: \"{trimmed}\"");
                errors.push(DbmlError {
                    line: number,
                    message,
                });
            }
            continue;
        }
        if current.is_none() {
            let message = format!("Unexpected: \"{trimmed}\"");
            errors.push(DbmlError {
                line: number,
                message,
            });
        }
    }
    if let Some(table) = current {
        let message = format!("Unclosed Table block: \"{}\"", table.name);
        errors.push(DbmlError {
            line: table.line,
            message,
        });
        tables.push(table);
    }
    (tables, refs)
}

/// `parseDbml`: the tables of the text, laid out in a grid, and the relations of
/// its `Ref:` lines and of the `ref:` in a column's brackets, in that order. A
/// line that is not DBML is an error with its line, and the rest is read. The
/// ids come from the minters: the columns as they are read, then the tables,
/// then the relations.
pub fn parse_dbml(text: &str, minters: &mut dyn IdMinters) -> ParseResult {
    if trim(text).is_empty() {
        return ParseResult::default();
    }
    let mut errors = Vec::new();
    let (parsed, refs) = read_lines(text, &mut errors, minters);

    let positions = grid_positions(parsed.len());
    let tables: Vec<SchemaTable> = parsed
        .iter()
        .zip(positions)
        .map(|(table, position)| SchemaTable {
            id: minters.table(),
            name: table.name.clone(),
            columns: table.columns.iter().map(|c| c.column.clone()).collect(),
            position,
            extra: Extra::new(),
        })
        .collect();
    // By name in any case; of tables with one name the last.
    let by_name: HashMap<String, Named> = tables
        .iter()
        .map(|t| (t.name.to_lowercase(), Named::new(t)))
        .collect();

    let mut relationships = Vec::new();
    for reference in refs {
        let source = by_name.get(&reference.source.0.to_lowercase());
        let target = by_name.get(&reference.target.0.to_lowercase());
        let (Some(source), Some(target)) = (source, target) else {
            let message = "Ref references unknown table".to_owned();
            errors.push(DbmlError {
                line: reference.line,
                message,
            });
            continue;
        };
        let source_column = source.column(&reference.source.1);
        let target_column = target.column(&reference.target.1);
        let (Some(source_column), Some(target_column)) = (source_column, target_column) else {
            let message = "Ref references unknown column".to_owned();
            errors.push(DbmlError {
                line: reference.line,
                message,
            });
            continue;
        };
        relationships.push(SchemaRelationship {
            id: minters.relation(),
            relation_type: reference.kind,
            source_column_id: source_column.id.clone(),
            source_table_id: source.table.id.clone(),
            target_column_id: target_column.id.clone(),
            target_table_id: target.table.id.clone(),
            extra: Extra::new(),
        });
    }

    for (table, parsed_table) in tables.iter().zip(&parsed) {
        for parsed_column in &parsed_table.columns {
            let Some((ref_table, ref_column)) = &parsed_column.inline_ref else {
                continue;
            };
            let Some(referenced) = by_name.get(&ref_table.to_lowercase()) else {
                continue;
            };
            let Some(referenced_column) = referenced.column(ref_column) else {
                continue;
            };
            relationships.push(SchemaRelationship {
                id: minters.relation(),
                relation_type: RelationKind::OneToMany,
                source_column_id: referenced_column.id.clone(),
                source_table_id: referenced.table.id.clone(),
                target_column_id: parsed_column.column.id.clone(),
                target_table_id: table.id.clone(),
                extra: Extra::new(),
            });
        }
    }
    ParseResult {
        errors,
        relationships,
        tables,
    }
}
