//! The SQL that is read.

use logic_diagram::{
    ColumnType, ParseResult, RelationKind, SequentialMinters,
    SqlDialect::{self, Mysql, Postgresql, Sqlite},
    TableColumn, parse_sql_ddl,
};

pub(super) fn read(sql: &str, dialect: SqlDialect) -> ParseResult {
    parse_sql_ddl(sql, dialect, &mut SequentialMinters::default())
}

pub(super) fn column_of<'a>(result: &'a ParseResult, table: &str, name: &str) -> &'a TableColumn {
    let table = result.tables.iter().find(|t| t.name == table).unwrap();
    table.columns.iter().find(|c| c.name == name).unwrap()
}

#[test]
fn a_create_table_is_read_with_its_columns_and_types() {
    let result = read(
        "
        CREATE TABLE users (
          id INT NOT NULL PRIMARY KEY,
          name VARCHAR(255),
          email TEXT NOT NULL,
          active BOOLEAN
        );
      ",
        Postgresql,
    );
    assert_eq!(result.tables.len(), 1);
    assert_eq!(result.tables[0].name, "users");
    assert_eq!(result.tables[0].id, "t_1");
    assert_eq!(result.tables[0].columns.len(), 4);
    assert_eq!(result.errors.len(), 0);
    let id = column_of(&result, "users", "id");
    assert_eq!(id.column_type, ColumnType::Int);
    assert!(id.constraints.is_primary_key && !id.constraints.is_nullable);
    let name = column_of(&result, "users", "name");
    assert_eq!(name.column_type, ColumnType::Varchar);
    assert!(name.constraints.is_nullable);
    let email = column_of(&result, "users", "email");
    assert_eq!(email.column_type, ColumnType::Text);
    assert!(!email.constraints.is_nullable);
    assert_eq!(
        column_of(&result, "users", "active").column_type,
        ColumnType::Boolean
    );
}

#[test]
fn several_create_tables_are_several_tables() {
    let result = read(
        "
        CREATE TABLE users (id INT PRIMARY KEY);
        CREATE TABLE posts (id INT PRIMARY KEY, title VARCHAR(255));
        CREATE TABLE comments (id INT PRIMARY KEY, body TEXT);
      ",
        Postgresql,
    );
    let names: Vec<&str> = result.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["users", "posts", "comments"]);
}

#[test]
fn a_primary_key_is_read_inline_and_as_a_table_constraint() {
    let inline = read(
        "CREATE TABLE t (id INT PRIMARY KEY, name TEXT);",
        Postgresql,
    );
    let id = column_of(&inline, "t", "id");
    assert!(id.constraints.is_primary_key && !id.constraints.is_nullable);
    let table_level = read(
        "CREATE TABLE t (\n id INT NOT NULL,\n name TEXT,\n PRIMARY KEY (id)\n);",
        Postgresql,
    );
    assert!(
        column_of(&table_level, "t", "id")
            .constraints
            .is_primary_key
    );
}

const USERS: &str = "CREATE TABLE users (\n id INT PRIMARY KEY\n);\n";

#[test]
fn a_foreign_key_is_a_relation_from_the_table_it_points_at() {
    let sql = format!(
        "{USERS}CREATE TABLE posts (\n id INT PRIMARY KEY,\n user_id INT NOT NULL,\n FOREIGN KEY (user_id) REFERENCES users(id)\n);"
    );
    let result = read(&sql, Postgresql);
    assert_eq!(result.relationships.len(), 1);
    let link = &result.relationships[0];
    assert_eq!(link.relation_type, RelationKind::OneToMany);
    assert_eq!(link.source_table_id, "t_1");
    assert_eq!(link.target_table_id, "t_2");
    assert_eq!(link.id, "r_1");
    assert!(
        column_of(&result, "posts", "user_id")
            .constraints
            .is_foreign_key
    );
}

#[test]
fn a_unique_foreign_key_is_one_to_one() {
    let inline = format!(
        "{USERS}CREATE TABLE profiles (id INT PRIMARY KEY, user_id INT NOT NULL UNIQUE, FOREIGN KEY (user_id) REFERENCES users(id));"
    );
    let table_level = format!(
        "{USERS}CREATE TABLE profiles (id INT PRIMARY KEY, user_id INT NOT NULL, FOREIGN KEY (user_id) REFERENCES users(id), UNIQUE (user_id));"
    );
    for sql in [inline, table_level] {
        let result = read(&sql, Postgresql);
        assert_eq!(result.relationships.len(), 1);
        assert_eq!(
            result.relationships[0].relation_type,
            RelationKind::OneToOne
        );
    }
}

#[test]
fn an_inline_references_is_a_relation() {
    let sql = format!(
        "{USERS}CREATE TABLE posts (id INT PRIMARY KEY, user_id INT REFERENCES users(id));"
    );
    let result = read(&sql, Postgresql);
    assert_eq!(result.relationships.len(), 1);
    assert_eq!(
        result.relationships[0].relation_type,
        RelationKind::OneToMany
    );
}

#[test]
fn the_syntax_of_each_dialect_is_read() {
    let mysql = read(
        "CREATE TABLE users (\n id INT NOT NULL AUTO_INCREMENT,\n name VARCHAR(255),\n PRIMARY KEY (id)\n) ENGINE=InnoDB;",
        Mysql,
    );
    assert_eq!(mysql.tables.len(), 1);
    let id = column_of(&mysql, "users", "id");
    assert_eq!(id.column_type, ColumnType::Int);
    assert!(id.constraints.is_primary_key);
    let serial = read(
        "CREATE TABLE users (id SERIAL PRIMARY KEY, name VARCHAR(255));",
        Postgresql,
    );
    assert_eq!(
        column_of(&serial, "users", "id").column_type,
        ColumnType::Serial
    );
    assert!(column_of(&serial, "users", "id").constraints.is_primary_key);
    let big = read(
        "CREATE TABLE events (id BIGSERIAL PRIMARY KEY);",
        Postgresql,
    );
    assert_eq!(
        column_of(&big, "events", "id").column_type,
        ColumnType::Bigint
    );
    let sqlite = read(
        "CREATE TABLE users (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT);",
        Sqlite,
    );
    assert_eq!(
        column_of(&sqlite, "users", "id").column_type,
        ColumnType::Int
    );
    assert!(column_of(&sqlite, "users", "id").constraints.is_primary_key);
}

#[test]
fn comments_are_stripped() {
    let line = read(
        "\n -- This is a comment\n CREATE TABLE users (\n id INT PRIMARY KEY, -- inline comment\n name TEXT\n );\n",
        Postgresql,
    );
    assert_eq!(line.tables.len(), 1);
    assert_eq!(line.tables[0].columns.len(), 2);
    assert_eq!(line.errors.len(), 0);
    let block = read(
        "/* Multi-line\n block comment */\n CREATE TABLE users (\n id INT PRIMARY KEY,\n name TEXT /* inline block comment */\n );",
        Postgresql,
    );
    assert_eq!(block.tables.len(), 1);
    assert_eq!(block.tables[0].columns.len(), 2);
}

#[test]
fn if_not_exists_is_read() {
    let result = read(
        "CREATE TABLE IF NOT EXISTS users (id INT PRIMARY KEY);",
        Postgresql,
    );
    assert_eq!(result.tables.len(), 1);
    assert_eq!(result.tables[0].name, "users");
}

#[test]
fn a_statement_that_is_no_create_table_is_an_error_beside_the_tables() {
    let result = read(
        "\n CREATE TABLE users (\n id INT PRIMARY KEY\n );\n THIS IS NOT VALID SQL;\n CREATE TABLE posts (\n id INT PRIMARY KEY\n );\n",
        Postgresql,
    );
    assert_eq!(result.tables.len(), 2);
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].line, 5);
    assert_eq!(
        result.errors[0].message,
        "[postgresql] Unsupported statement near line 5: THIS IS NOT VALID SQL..."
    );
}
