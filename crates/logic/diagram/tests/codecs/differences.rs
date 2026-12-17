//! Where this crate answers differently from `main` on purpose. Each test says
//! what `main` does, and checks what this crate does.

use crate::build::{column, plain, relation, table};
use logic_diagram::{
    ColumnType, DiagramSchema, RelationKind, SequentialMinters, SqlDialect, generate_dbml,
    parse_dbml, parse_sql_ddl,
};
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

/// `main` keeps its DBML type and symbol maps in plain objects, so a name that is
/// a property of `Object.prototype` finds one: a column of type `toString` is
/// written as the source of that function (`function toString() { [native code]
/// }`), a relation of kind `valueOf` likewise, and `constructor` and `__proto__`
/// read as DBML types (a column whose type is a function or an object). Here a
/// type or kind that is none of the known ones is written as `main` writes any
/// other: the type in lower case, the symbol as `undefined`; and `constructor`
/// and `__proto__` are unknown types.
#[test]
fn a_name_that_is_a_property_of_object_prototype_is_a_name_it_does_not_know() {
    let corpus: Value = serde_json::from_str(include_str!("corpus/dbml.json")).unwrap();
    let rows = corpus["prototypes"].as_array().unwrap();
    assert_eq!(rows.len(), 8);
    for row in rows {
        let name = row["name"].as_str().unwrap();
        let main = row["out"].as_str().unwrap();
        assert!(
            main.contains("[native code]") || main.contains("[object Object]"),
            "{name}"
        );

        let end = |id: &str| {
            table(
                id,
                id,
                vec![column("c", "c", ColumnType::from_text(name), plain)],
            )
        };
        let schema = DiagramSchema {
            tables: vec![end("a"), end("b")],
            relationships: vec![relation(
                "r",
                RelationKind::from_text(name),
                ("a", "c"),
                ("b", "c"),
            )],
        };
        let lower = name.to_lowercase();
        let block = |id: &str| format!("Table {id} {{\n  c {lower} [null]\n}}");
        let expected = format!("{}\n\n{}\n\nRef: a.c undefined b.c", block("a"), block("b"));
        assert_eq!(generate_dbml(&schema), expected, "{name}");

        if !row["reads"].is_null() {
            // `main` reads a column, with no string for a type; here an error and no column.
            assert_eq!(
                row["reads"]["errors"].as_array().unwrap().len(),
                0,
                "{name}"
            );
            let text = format!("Table t {{\n  c {name}\n}}");
            let read = parse_dbml(&text, &mut SequentialMinters::default());
            let message = format!("Unknown type \"{name}\" for column \"c\"");
            assert_eq!(read.errors.len(), 1, "{name}");
            assert_eq!(read.errors[0].message, message);
            assert_eq!(read.tables[0].columns.len(), 0);
        }
    }
}
