//! A schema as a Mermaid ER diagram (`generateMermaidER`).

use std::collections::HashMap;

use super::text::is_js_space;
use crate::schema::{DiagramSchema, RelationKind, TableColumn};

/// A table's name as a Mermaid entity: each run of white space is a `_`, in
/// capitals.
fn entity_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut in_space = false;
    for c in name.chars() {
        if is_js_space(c) {
            if !in_space {
                out.push('_');
            }
            in_space = true;
        } else {
            out.extend(c.to_uppercase());
            in_space = false;
        }
    }
    out
}

/// The notation between two entities. A kind that is none of the three has
/// none, which `main` writes as `undefined`. (A kind named like a property of
/// `Object.prototype` is a function there; DIFFERENCES.)
const fn notation(kind: &RelationKind) -> &'static str {
    match kind {
        RelationKind::OneToOne => "||--||",
        RelationKind::OneToMany => "||--o{",
        RelationKind::ManyToMany => "}o--o{",
        RelationKind::Other(_) => "undefined",
    }
}

const fn marker(column: &TableColumn) -> &'static str {
    if column.constraints.is_primary_key {
        " PK"
    } else if column.constraints.is_foreign_key {
        " FK"
    } else {
        ""
    }
}

/// `generateMermaidER`: `erDiagram`, an entity block for each table, and a line
/// for each relation whose two tables are in the schema and have names; a
/// schema with no table is empty.
pub fn generate_mermaid(schema: &DiagramSchema) -> String {
    if schema.tables.is_empty() {
        return String::new();
    }
    let mut lines = vec!["erDiagram".to_owned()];
    for table in &schema.tables {
        lines.push(format!("  {} {{", entity_name(&table.name)));
        for column in &table.columns {
            let kind = column.column_type.as_str().to_lowercase();
            let (name, mark) = (&column.name, marker(column));
            lines.push(format!("    {kind} {name}{mark}"));
        }
        lines.push("  }".to_owned());
    }
    // By id; of two with one id the last is kept.
    let names: HashMap<&str, String> = schema
        .tables
        .iter()
        .map(|table| (table.id.as_str(), entity_name(&table.name)))
        .collect();
    for relation in &schema.relationships {
        let source = names.get(relation.source_table_id.as_str());
        let target = names.get(relation.target_table_id.as_str());
        let (Some(source), Some(target)) = (source, target) else {
            continue;
        };
        if source.is_empty() || target.is_empty() {
            continue;
        }
        let symbol = notation(&relation.relation_type);
        lines.push(format!("  {source} {symbol} {target} : \"has\""));
    }
    lines.join("\n")
}
