//! What the corpus holds, read into this crate's types.

use logic_diagram::{
    ColumnConstraint, ColumnType, DbmlError, DiagramSchema, Extra, ParseResult, Position,
    RelationKind, SchemaRelationship, SchemaTable, SqlDialect, TableColumn,
};
use serde_json::{Value, json};

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap().to_owned()
}

fn flag(value: &Value, key: &str) -> bool {
    value["constraints"][key].as_bool().unwrap()
}

fn column(value: &Value) -> TableColumn {
    TableColumn {
        constraints: ColumnConstraint {
            is_foreign_key: flag(value, "isForeignKey"),
            is_nullable: flag(value, "isNullable"),
            is_primary_key: flag(value, "isPrimaryKey"),
            is_unique: flag(value, "isUnique"),
            extra: Extra::new(),
        },
        id: text(value, "id"),
        name: text(value, "name"),
        column_type: ColumnType::from_text(value["type"].as_str().unwrap()),
        extra: Extra::new(),
    }
}

fn table(value: &Value) -> SchemaTable {
    SchemaTable {
        id: text(value, "id"),
        name: text(value, "name"),
        columns: value["columns"]
            .as_array()
            .unwrap()
            .iter()
            .map(column)
            .collect(),
        position: Position {
            x: value["position"]["x"].as_f64().unwrap(),
            y: value["position"]["y"].as_f64().unwrap(),
        },
        extra: Extra::new(),
    }
}

fn relationship(value: &Value) -> SchemaRelationship {
    SchemaRelationship {
        id: text(value, "id"),
        relation_type: RelationKind::from_text(value["relationType"].as_str().unwrap()),
        source_column_id: text(value, "sourceColumnId"),
        source_table_id: text(value, "sourceTableId"),
        target_column_id: text(value, "targetColumnId"),
        target_table_id: text(value, "targetTableId"),
        extra: Extra::new(),
    }
}

/// A schema, as the corpus writes it.
pub(crate) fn schema(value: &Value) -> DiagramSchema {
    DiagramSchema {
        tables: value["tables"]
            .as_array()
            .unwrap()
            .iter()
            .map(table)
            .collect(),
        relationships: value["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .map(relationship)
            .collect(),
    }
}

pub(crate) fn dialect(name: &str) -> SqlDialect {
    match name {
        "mysql" => SqlDialect::Mysql,
        "postgresql" => SqlDialect::Postgresql,
        "sqlite" => SqlDialect::Sqlite,
        other => panic!("no dialect {other}"),
    }
}

pub(crate) const DIALECTS: [&str; 3] = ["mysql", "postgresql", "sqlite"];

/// What a parser read, as `main`'s answer is written in the corpus.
pub(crate) fn parsed(result: &ParseResult) -> Value {
    let errors: Vec<&DbmlError> = result.errors.iter().collect();
    let errors: Vec<Value> = errors
        .into_iter()
        .map(|e| json!({"line": e.line, "message": e.message}))
        .collect();
    let schema = serde_json::to_value(result.schema()).unwrap();
    json!({
        "errors": errors,
        "relationships": schema["relationships"],
        "tables": schema["tables"],
    })
}
