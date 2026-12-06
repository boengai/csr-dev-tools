//! A schema as SQL (`generateSql`).

use std::collections::HashMap;

use super::create::{
    generate_create_table, generate_foreign_keys, generate_junction_table, inline_foreign_keys,
    is_many_to_many, tables_by_id,
};
use super::order::sorted;
use crate::codecs::text::trim_end;
use crate::schema::{DiagramSchema, SchemaTable, SqlDialect};

/// A SQLite table with the keys that point at it written into it, before its
/// closing `);`.
fn sqlite_table(
    table: &SchemaTable,
    schema: &DiagramSchema,
    by_id: &HashMap<&str, &SchemaTable>,
) -> String {
    let keys = inline_foreign_keys(table, schema, by_id);
    let create = generate_create_table(table, SqlDialect::Sqlite);
    if keys.is_empty() {
        return create;
    }
    // A table always ends with `);`.
    let body = create.strip_suffix(");").unwrap_or(&create);
    format!("{},\n{}\n);", trim_end(body), keys.join(",\n"))
}

/// `generateSql`: each table, in the order of its keys; a junction table for
/// each many-to-many relation; and, but for SQLite, which has its keys in the
/// tables, an `ALTER TABLE` for each key. The statements are separated by a
/// blank line. A schema with no table is empty.
pub fn generate_sql(schema: &DiagramSchema, dialect: SqlDialect) -> String {
    if schema.tables.is_empty() {
        return String::new();
    }
    let by_id = tables_by_id(&schema.tables);
    let mut parts: Vec<String> = sorted(&schema.tables, &schema.relationships)
        .into_iter()
        .map(|table| {
            if dialect == SqlDialect::Sqlite {
                sqlite_table(table, schema, &by_id)
            } else {
                generate_create_table(table, dialect)
            }
        })
        .collect();
    parts.extend(
        schema
            .relationships
            .iter()
            .filter(|relation| is_many_to_many(relation))
            .filter_map(|relation| generate_junction_table(relation, &by_id, dialect)),
    );
    let keys = generate_foreign_keys(&schema.relationships, &schema.tables, dialect);
    if !keys.is_empty() {
        parts.push(keys);
    }
    parts.join("\n\n")
}
