//! The statements of one table, one junction and one key (`generateCreateTable`,
//! `generateForeignKeys`, `generateJunctionTable`).

use std::collections::HashMap;

use super::types::map_column_type;
use crate::schema::{
    ColumnType, DiagramSchema, RelationKind, SchemaRelationship, SchemaTable, SqlDialect,
    TableColumn,
};

/// The end of a `CREATE TABLE` of the dialect, from its closing parenthesis.
pub(super) const fn suffix(dialect: SqlDialect) -> &'static str {
    match dialect {
        SqlDialect::Mysql => ") ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;",
        SqlDialect::Postgresql | SqlDialect::Sqlite => ");",
    }
}

/// `generateCreateTable`.
pub fn generate_create_table(table: &SchemaTable, dialect: SqlDialect) -> String {
    if table.columns.is_empty() {
        return format!("CREATE TABLE {} (\n{}", table.name, suffix(dialect));
    }
    let mut lines = Vec::new();
    let mut primary_keys: Vec<&str> = Vec::new();
    for column in &table.columns {
        let constraints = &column.constraints;
        let name = &column.name;
        let is_serial_key = column.column_type == ColumnType::Serial && constraints.is_primary_key;
        let mut parts = Vec::new();
        if dialect == SqlDialect::Sqlite && is_serial_key {
            parts.push(format!("  {name} INTEGER PRIMARY KEY AUTOINCREMENT"));
        } else if dialect == SqlDialect::Mysql && is_serial_key {
            parts.push(format!(
                "  {name} {}",
                map_column_type(&column.column_type, dialect)
            ));
            if !constraints.is_nullable {
                parts.push("NOT NULL".to_owned());
            }
            parts.push("AUTO_INCREMENT".to_owned());
            primary_keys.push(name);
        } else {
            parts.push(format!(
                "  {name} {}",
                map_column_type(&column.column_type, dialect)
            ));
            if constraints.is_primary_key && dialect == SqlDialect::Postgresql {
                parts.push("PRIMARY KEY".to_owned());
            } else if constraints.is_primary_key {
                primary_keys.push(name);
            }
            if !constraints.is_nullable {
                parts.push("NOT NULL".to_owned());
            }
            if constraints.is_unique && !constraints.is_primary_key {
                parts.push("UNIQUE".to_owned());
            }
        }
        lines.push(parts.join(" "));
    }
    if dialect != SqlDialect::Postgresql && !primary_keys.is_empty() {
        lines.push(format!("  PRIMARY KEY ({})", primary_keys.join(", ")));
    }
    format!(
        "CREATE TABLE {} (\n{}\n{}",
        table.name,
        lines.join(",\n"),
        suffix(dialect)
    )
}

/// The tables by id; a second table with an id replaces the first, as a `Map`
/// built from the list does.
pub(super) fn tables_by_id(tables: &[SchemaTable]) -> HashMap<&str, &SchemaTable> {
    tables.iter().map(|t| (t.id.as_str(), t)).collect()
}

fn column_by_id<'a>(table: &'a SchemaTable, id: &str) -> Option<&'a TableColumn> {
    table.columns.iter().find(|c| c.id == id)
}

/// A relation's two tables and columns, where each is in the schema: the source
/// (the referenced side) and the target (the side with the key).
pub(super) struct Ends<'a> {
    pub(super) source: &'a SchemaTable,
    pub(super) source_column: &'a TableColumn,
    pub(super) target: &'a SchemaTable,
    pub(super) target_column: &'a TableColumn,
}

pub(super) fn ends<'a>(
    relation: &SchemaRelationship,
    tables: &HashMap<&str, &'a SchemaTable>,
) -> Option<Ends<'a>> {
    let source = *tables.get(relation.source_table_id.as_str())?;
    let target = *tables.get(relation.target_table_id.as_str())?;
    Some(Ends {
        source,
        source_column: column_by_id(source, &relation.source_column_id)?,
        target,
        target_column: column_by_id(target, &relation.target_column_id)?,
    })
}

pub(super) fn is_many_to_many(relation: &SchemaRelationship) -> bool {
    relation.relation_type == RelationKind::ManyToMany
}

/// `generateForeignKeys`: an `ALTER TABLE` for each relation that is not many to
/// many, whose ends are in the schema. SQLite has none: its keys are in the
/// `CREATE TABLE`.
pub fn generate_foreign_keys(
    relationships: &[SchemaRelationship],
    tables: &[SchemaTable],
    dialect: SqlDialect,
) -> String {
    if dialect == SqlDialect::Sqlite {
        return String::new();
    }
    let by_id = tables_by_id(tables);
    let statements: Vec<String> = relationships
        .iter()
        .filter(|relation| !is_many_to_many(relation))
        .filter_map(|relation| ends(relation, &by_id))
        .map(|e| {
            let (table, column) = (&e.target.name, &e.target_column.name);
            format!(
                "ALTER TABLE {table} ADD CONSTRAINT fk_{table}_{column}\n  FOREIGN KEY ({column}) REFERENCES {}({});",
                e.source.name, e.source_column.name
            )
        })
        .collect();
    statements.join("\n\n")
}

/// `generateJunctionTable`: the table of a many-to-many relation, or none where
/// an end is not in the schema.
pub(super) fn generate_junction_table(
    relation: &SchemaRelationship,
    tables: &HashMap<&str, &SchemaTable>,
    dialect: SqlDialect,
) -> Option<String> {
    let e = ends(relation, tables)?;
    let (source, target) = (&e.source.name, &e.target.name);
    let key_type = |column: &TableColumn| {
        let column_type = match column.column_type {
            ColumnType::Serial => &ColumnType::Int,
            _ => &column.column_type,
        };
        map_column_type(column_type, dialect)
    };
    let (source_key, target_key) = (format!("{source}_id"), format!("{target}_id"));
    let lines = [
        format!("  {source_key} {} NOT NULL", key_type(e.source_column)),
        format!("  {target_key} {} NOT NULL", key_type(e.target_column)),
        format!("  PRIMARY KEY ({source_key}, {target_key})"),
        format!(
            "  FOREIGN KEY ({source_key}) REFERENCES {source}({})",
            e.source_column.name
        ),
        format!(
            "  FOREIGN KEY ({target_key}) REFERENCES {target}({})",
            e.target_column.name
        ),
    ];
    Some(format!(
        "CREATE TABLE {source}_{target} (\n{}\n{}",
        lines.join(",\n"),
        suffix(dialect)
    ))
}

/// `generateInlineForeignKeys`: the `FOREIGN KEY` lines of a table, for SQLite.
pub(super) fn inline_foreign_keys(
    table: &SchemaTable,
    schema: &DiagramSchema,
    tables: &HashMap<&str, &SchemaTable>,
) -> Vec<String> {
    schema
        .relationships
        .iter()
        .filter(|relation| !is_many_to_many(relation) && relation.target_table_id == table.id)
        .filter_map(|relation| {
            let source = *tables.get(relation.source_table_id.as_str())?;
            let source_column = column_by_id(source, &relation.source_column_id)?;
            let target_column = column_by_id(table, &relation.target_column_id)?;
            Some(format!(
                "  FOREIGN KEY ({}) REFERENCES {}({})",
                target_column.name, source.name, source_column.name
            ))
        })
        .collect()
}
