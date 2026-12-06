//! Where this crate answers differently from `main` on purpose. Each test says
//! what `main` does, and checks what this crate does.

use logic_diagram::{ColumnType, SequentialMinters, SqlDialect, parse_sql_ddl};
use serde_json::Value;

/// `main` reads a definition that starts with `CONSTRAINT` by cutting `CONSTRAINT
/// <name> ` off it and reading what is left. Where there is nothing to cut (no
/// name, or no space after it: `CONSTRAINT pk`, or a column named `constraints`)
/// what is left is the definition itself, and it reads it again, until the stack
/// is full: `RangeError: Maximum call stack size exceeded` out of `importFromSql`.
/// Here it is read as a column, or as nothing where it has no type.
#[test]
fn a_definition_that_starts_with_constraint_and_has_no_name_to_cut_is_a_column() {
    let main = [
        ("CONSTRAINT", None),
        ("CONSTRAINT pk", Some(("CONSTRAINT", ColumnType::Text))),
        ("CONSTRAINTS int", Some(("CONSTRAINTS", ColumnType::Int))),
        (
            "constraint_name TEXT",
            Some(("constraint_name", ColumnType::Text)),
        ),
        ("constraint\tpk", Some(("constraint", ColumnType::Text))),
        ("constraınt x", Some(("constraınt", ColumnType::Text))),
    ];
    let mut threw = Vec::new();
    let rows: Vec<Value> = serde_json::from_str::<Value>(include_str!("corpus/sql.json")).unwrap()
        ["parse"]
        .as_array()
        .unwrap()
        .clone();
    for row in &rows {
        if row["out"].get("threw").is_some() {
            assert_eq!(
                row["out"]["threw"],
                "RangeError: Maximum call stack size exceeded"
            );
            threw.push(row["sql"].as_str().unwrap().to_owned());
        }
    }
    let ours: Vec<String> = main
        .iter()
        .map(|(def, _)| format!("CREATE TABLE t (id INT, {def});"))
        .collect();
    assert_eq!(threw, ours, "the rows where main throws");

    for (def, column) in main {
        let sql = format!("CREATE TABLE t (id INT, {def});");
        let read = parse_sql_ddl(
            &sql,
            SqlDialect::Postgresql,
            &mut SequentialMinters::default(),
        );
        let columns: Vec<(&str, &ColumnType)> = read.tables[0]
            .columns
            .iter()
            .map(|c| (c.name.as_str(), &c.column_type))
            .collect();
        let mut expected = vec![("id", &ColumnType::Int)];
        expected.extend(column.as_ref().map(|(name, ty)| (*name, ty)));
        assert_eq!(columns, expected, "{def}");
        assert!(read.errors.is_empty(), "{def}");
    }
}

/// A `CONSTRAINT` with a name still cuts: the constraint after it is read, as it
/// is in `main`, and the loop that replaced the recursion reads several.
#[test]
fn a_named_constraint_is_read_past_as_in_main() {
    let sql = "CREATE TABLE u (id INT, CONSTRAINT a CONSTRAINT b PRIMARY KEY (id), CONSTRAINT fk FOREIGN KEY (id) REFERENCES u(id));";
    let read = parse_sql_ddl(
        sql,
        SqlDialect::Postgresql,
        &mut SequentialMinters::default(),
    );
    assert!(read.tables[0].columns[0].constraints.is_primary_key);
    assert_eq!(read.relationships.len(), 1);
}
