//! What a column of the SQL is read as.

use logic_diagram::{
    ColumnType, Position,
    SqlDialect::{Mysql, Postgresql},
};

use super::read::read;

#[test]
fn a_type_is_read_as_the_diagram_type_it_maps_to() {
    use ColumnType::{Bigint, Blob, Boolean, Date, Decimal, Float, Int, Json, Text, Timestamp};
    use ColumnType::{Uuid, Varchar};
    let types = [
        (Int, "INT"),
        (Int, "INTEGER"),
        (Bigint, "BIGINT"),
        (Varchar, "VARCHAR(255)"),
        (Varchar, "CHAR(50)"),
        (Text, "TEXT"),
        (Text, "MEDIUMTEXT"),
        (Text, "LONGTEXT"),
        (Boolean, "BOOLEAN"),
        (Boolean, "BOOL"),
        (Date, "DATE"),
        (Timestamp, "TIMESTAMP"),
        (Timestamp, "DATETIME"),
        (Float, "FLOAT"),
        (Float, "REAL"),
        (Float, "DOUBLE"),
        (Decimal, "DECIMAL(10,2)"),
        (Decimal, "NUMERIC(8,3)"),
        (Uuid, "UUID"),
        (Json, "JSON"),
        (Json, "JSONB"),
        (Blob, "BLOB"),
        (Blob, "BYTEA"),
        (Blob, "BINARY"),
        (Blob, "VARBINARY"),
    ];
    for (expected, sql_type) in types {
        let result = read(&format!("CREATE TABLE t (col {sql_type});"), Postgresql);
        assert_eq!(
            result.tables[0].columns[0].column_type, expected,
            "{sql_type}"
        );
    }
}

#[test]
fn tinyint_1_is_boolean_and_char_36_is_a_uuid() {
    let flag = read("CREATE TABLE t (active TINYINT(1));", Mysql);
    assert_eq!(flag.tables[0].columns[0].column_type, ColumnType::Boolean);
    let guid = read("CREATE TABLE t (guid CHAR(36));", Mysql);
    assert_eq!(guid.tables[0].columns[0].column_type, ColumnType::Uuid);
}

#[test]
fn unique_is_read() {
    let result = read("CREATE TABLE t (email VARCHAR(255) UNIQUE);", Postgresql);
    assert!(result.tables[0].columns[0].constraints.is_unique);
}

#[test]
fn a_default_clause_is_dropped() {
    let result = read(
        "\n CREATE TABLE t (\n status VARCHAR(20) DEFAULT 'active',\n count INT DEFAULT 0\n );",
        Postgresql,
    );
    let names: Vec<&str> = result.tables[0]
        .columns
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["status", "count"]);
}

#[test]
fn quoted_names_are_read_without_their_quotes() {
    let double = read(
        r#"CREATE TABLE "my_table" ("my_col" INT PRIMARY KEY);"#,
        Postgresql,
    );
    assert_eq!(double.tables[0].name, "my_table");
    assert_eq!(double.tables[0].columns[0].name, "my_col");
    let tick = read("CREATE TABLE `users` (`id` INT PRIMARY KEY);", Mysql);
    assert_eq!(tick.tables[0].name, "users");
    assert_eq!(tick.tables[0].columns[0].name, "id");
}

#[test]
fn tables_are_laid_out_in_a_grid() {
    let result = read(
        "CREATE TABLE a (id INT PRIMARY KEY);\n CREATE TABLE b (id INT PRIMARY KEY);\n CREATE TABLE c (id INT PRIMARY KEY);\n CREATE TABLE d (id INT PRIMARY KEY);",
        Postgresql,
    );
    assert_eq!(result.tables[0].position, Position { x: 0.0, y: 0.0 });
    assert_eq!(result.tables[3].position, Position { x: 0.0, y: 550.0 });
}

#[test]
fn no_text_and_only_comments_read_nothing() {
    for sql in ["", "\n -- Just a comment\n /* Another comment */\n "] {
        let result = read(sql, Postgresql);
        assert!(
            result.tables.is_empty() && result.relationships.is_empty() && result.errors.is_empty()
        );
    }
}
