//! A schema as DBML (`generateDbml`).

use std::collections::HashMap;

use crate::schema::{DiagramSchema, RelationKind, TableColumn};

/// The column's tags: `pk`, `unique` where it is not the key, and `null` or, but
/// for a key, `not null`. A column always has one.
fn constraints(column: &TableColumn) -> String {
    let c = &column.constraints;
    let mut tags = Vec::new();
    if c.is_primary_key {
        tags.push("pk");
    }
    if c.is_unique && !c.is_primary_key {
        tags.push("unique");
    }
    if c.is_nullable {
        tags.push("null");
    }
    if !c.is_nullable && !c.is_primary_key {
        tags.push("not null");
    }
    format!(" [{}]", tags.join(", "))
}

/// The symbol between a relation's two columns. A kind that is none of the three
/// has none, which `main` writes as `undefined`.
fn symbol(kind: &RelationKind) -> &'static str {
    match kind {
        RelationKind::OneToOne => "-",
        RelationKind::OneToMany => "<",
        RelationKind::ManyToMany => "<>",
        RelationKind::Other(_) => "undefined",
    }
}

/// `generateDbml`: a `Table` block for each table, then a `Ref:` for each
/// relation whose tables and columns are in the schema and have names. Blocks are
/// separated by a blank line; a schema with no table is empty.
pub fn generate_dbml(schema: &DiagramSchema) -> String {
    if schema.tables.is_empty() {
        return String::new();
    }
    let mut blocks: Vec<String> = schema
        .tables
        .iter()
        .map(|table| {
            let mut lines = vec![format!("Table {} {{", table.name)];
            for column in &table.columns {
                let type_name = column.column_type.as_str().to_lowercase();
                let tags = constraints(column);
                lines.push(format!("  {} {type_name}{tags}", column.name));
            }
            lines.push("}".to_owned());
            lines.join("\n")
        })
        .collect();

    // By id; of two with one id the last is kept, with its columns.
    let mut names: HashMap<&str, (&str, HashMap<&str, &str>)> = HashMap::new();
    for table in &schema.tables {
        let columns = table
            .columns
            .iter()
            .map(|c| (c.id.as_str(), c.name.as_str()));
        names.insert(&table.id, (&table.name, columns.collect()));
    }
    for relation in &schema.relationships {
        let source = names.get(relation.source_table_id.as_str());
        let target = names.get(relation.target_table_id.as_str());
        let (Some((source_table, source_columns)), Some((target_table, target_columns))) =
            (source, target)
        else {
            continue;
        };
        let source_column = source_columns.get(relation.source_column_id.as_str());
        let target_column = target_columns.get(relation.target_column_id.as_str());
        let (Some(source_column), Some(target_column)) = (source_column, target_column) else {
            continue;
        };
        // A name that is empty is false in `main`'s test, and the relation is left out.
        if [source_table, target_table, source_column, target_column]
            .iter()
            .any(|name| name.is_empty())
        {
            continue;
        }
        let symbol = symbol(&relation.relation_type);
        blocks.push(format!(
            "Ref: {source_table}.{source_column} {symbol} {target_table}.{target_column}"
        ));
    }
    blocks.join("\n\n")
}
