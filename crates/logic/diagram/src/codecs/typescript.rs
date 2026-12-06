//! A schema as TypeScript types (`generateTypeScript`).

use super::text::is_js_space;
use crate::schema::{ColumnType, DiagramSchema};

/// The TypeScript type of a column type. One that is none of the thirteen has
/// none, which `main` writes as `undefined`. (`main` looks it up in a plain
/// object, so a type named like a property of `Object.prototype`, such as
/// `constructor`, is written as that function's source; DIFFERENCES.)
const fn ts_type(column_type: &ColumnType) -> &'static str {
    match column_type {
        ColumnType::Bigint
        | ColumnType::Decimal
        | ColumnType::Float
        | ColumnType::Int
        | ColumnType::Serial => "number",
        ColumnType::Blob => "Uint8Array",
        ColumnType::Boolean => "boolean",
        ColumnType::Date | ColumnType::Timestamp => "Date",
        ColumnType::Json => "Record<string, unknown>",
        ColumnType::Text | ColumnType::Uuid | ColumnType::Varchar => "string",
        ColumnType::Other(_) => "undefined",
    }
}

/// `snakeToCamel`: each `_` that is followed by a letter from `a` to `z` is
/// dropped and the letter is a capital.
fn snake_to_camel(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut chars = name.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(next) if c == '_' && next.is_ascii_lowercase() => {
                out.push(next.to_ascii_uppercase());
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// One word of a name: its first UTF-16 unit as a capital, which leaves a letter
/// outside the basic plane as it is, and the rest in lower case.
fn capitalised(part: &str) -> String {
    let mut chars = part.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let head = if first.len_utf16() == 1 {
        first.to_uppercase().to_string()
    } else {
        first.to_string()
    };
    head + &chars.as_str().to_lowercase()
}

/// `toPascalCase`: the words of a name, split at runs of `_`, `-` and white space.
fn pascal_case(name: &str) -> String {
    name.split(|c: char| c == '_' || c == '-' || is_js_space(c))
        .map(capitalised)
        .collect()
}

/// `generateTypeScript`: an `export type` for each table, with a property for
/// each column (camel case, `| null` where it can be) and a blank line between
/// them; a schema with no table is empty.
pub fn generate_typescript(schema: &DiagramSchema) -> String {
    let blocks: Vec<String> = schema
        .tables
        .iter()
        .map(|table| {
            let mut lines = vec![format!("export type {} = {{", pascal_case(&table.name))];
            for column in &table.columns {
                let nullable = if column.constraints.is_nullable {
                    " | null"
                } else {
                    ""
                };
                let name = snake_to_camel(&column.name);
                let kind = ts_type(&column.column_type);
                lines.push(format!("  {name}: {kind}{nullable}"));
            }
            lines.push("}".to_owned());
            lines.join("\n")
        })
        .collect();
    blocks.join("\n\n")
}
