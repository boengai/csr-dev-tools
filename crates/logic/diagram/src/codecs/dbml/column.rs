//! One line of a table block: a column and its brackets (`parseColumnLine`).

use super::scan::{brackets, inline_ref};
use crate::codecs::text::{is_js_space, trim};
use crate::document::DbmlError;
use crate::minters::IdMinters;
use crate::schema::{ColumnConstraint, ColumnType, Extra, TableColumn};

/// A column read, and the `ref:` its brackets hold.
pub(super) struct ParsedColumn {
    pub(super) column: TableColumn,
    /// The table and column, in lower case.
    pub(super) inline_ref: Option<(String, String)>,
}

/// `DBML_TYPE_REVERSE`: the type a DBML name is, in any case.
fn dbml_type(token: &str) -> Option<ColumnType> {
    Some(match token.to_lowercase().as_str() {
        "bigint" => ColumnType::Bigint,
        "blob" => ColumnType::Blob,
        "bool" | "boolean" => ColumnType::Boolean,
        "date" => ColumnType::Date,
        "decimal" => ColumnType::Decimal,
        "float" => ColumnType::Float,
        "int" | "integer" => ColumnType::Int,
        "json" | "jsonb" => ColumnType::Json,
        "serial" => ColumnType::Serial,
        "text" => ColumnType::Text,
        "timestamp" => ColumnType::Timestamp,
        "uuid" => ColumnType::Uuid,
        "varchar" => ColumnType::Varchar,
        _ => return None,
    })
}

/// `parseConstraintBrackets`: the flags the comma-separated parts set, and the
/// `ref:` of the last part that has a good one. Nothing is nullable unless a
/// part says `null`.
fn constraints(inner: &str) -> (ColumnConstraint, Option<(String, String)>) {
    let mut flags = ColumnConstraint::default();
    let mut reference = None;
    for part in inner.split(',').map(|part| trim(part).to_lowercase()) {
        match part.as_str() {
            "pk" | "primary key" => {
                flags.is_primary_key = true;
                flags.is_nullable = false;
            }
            "unique" => flags.is_unique = true,
            "null" => flags.is_nullable = true,
            "not null" => flags.is_nullable = false,
            // `increment` is inferred from the type `SERIAL`.
            _ => {
                let target = part
                    .strip_prefix("ref:")
                    .and_then(|text| inline_ref(trim(text)));
                if let Some((table, column)) = target {
                    reference = Some((table.to_owned(), column.to_owned()));
                    flags.is_foreign_key = true;
                }
            }
        }
    }
    (flags, reference)
}

/// `parseColumnLine`: a column from `name type [constraints]`. A line with no
/// type, or a type that is none of DBML's, is an error and no column. A line of
/// a lone brace is nothing.
pub(super) fn parse_column_line(
    trimmed: &str,
    line: u32,
    errors: &mut Vec<DbmlError>,
    minters: &mut dyn IdMinters,
) -> Option<ParsedColumn> {
    if trimmed == "{" || trimmed == "}" {
        return None;
    }
    let (main, inner) =
        brackets(trimmed).map_or((trimmed, ""), |(main, inner)| (trim(main), inner));
    let mut tokens = main.split(is_js_space).filter(|token| !token.is_empty());
    let (Some(name), Some(type_token)) = (tokens.next(), tokens.next()) else {
        let message = format!("Invalid column definition: \"{trimmed}\"");
        errors.push(DbmlError { line, message });
        return None;
    };
    let Some(column_type) = dbml_type(type_token) else {
        let message = format!("Unknown type \"{type_token}\" for column \"{name}\"");
        errors.push(DbmlError { line, message });
        return None;
    };
    let (flags, inline_ref) = if inner.is_empty() {
        let flags = ColumnConstraint {
            is_nullable: true,
            ..ColumnConstraint::default()
        };
        (flags, None)
    } else {
        constraints(inner)
    };
    let column = TableColumn {
        constraints: flags,
        id: minters.column(),
        name: name.to_owned(),
        column_type,
        extra: Extra::new(),
    };
    Some(ParsedColumn { column, inline_ref })
}
