//! The SQL that is written.

use logic_diagram::{
    ColumnType, DiagramSchema, RelationKind,
    SqlDialect::{Mysql, Postgresql, Sqlite},
    generate_create_table, generate_foreign_keys, generate_sql, map_column_type,
};

use crate::build::{column, key, plain, relation, required, table, users_and_posts};

#[test]
fn each_type_is_written_as_the_dialect_has_it() {
    use ColumnType::{Bigint, Blob, Boolean, Date, Decimal, Float, Int, Json, Serial, Text};
    use ColumnType::{Timestamp, Uuid, Varchar};
    // postgresql, mysql, sqlite
    let types = [
        (Int, ["INTEGER", "INT", "INTEGER"]),
        (Bigint, ["BIGINT", "BIGINT", "INTEGER"]),
        (Serial, ["SERIAL", "INT", "INTEGER"]),
        (Varchar, ["VARCHAR(255)", "VARCHAR(255)", "TEXT"]),
        (Text, ["TEXT", "TEXT", "TEXT"]),
        (Boolean, ["BOOLEAN", "TINYINT(1)", "INTEGER"]),
        (Date, ["DATE", "DATE", "TEXT"]),
        (Timestamp, ["TIMESTAMP", "TIMESTAMP", "TEXT"]),
        (Float, ["REAL", "FLOAT", "REAL"]),
        (Decimal, ["DECIMAL(10,2)", "DECIMAL(10,2)", "REAL"]),
        (Uuid, ["UUID", "CHAR(36)", "TEXT"]),
        (Json, ["JSONB", "JSON", "TEXT"]),
        (Blob, ["BYTEA", "BLOB", "BLOB"]),
    ];
    for (column_type, [postgresql, mysql, sqlite]) in types {
        assert_eq!(map_column_type(&column_type, Postgresql), postgresql);
        assert_eq!(map_column_type(&column_type, Mysql), mysql);
        assert_eq!(map_column_type(&column_type, Sqlite), sqlite);
    }
}

#[test]
fn a_type_it_does_not_know_is_kept() {
    for text in ["CHAR", "toString", "__proto__"] {
        for dialect in [Mysql, Postgresql, Sqlite] {
            assert_eq!(map_column_type(&ColumnType::from_text(text), dialect), text);
        }
    }
}

#[test]
fn a_postgresql_table_has_its_primary_key_in_its_column() {
    let users = table(
        "users",
        "t1",
        vec![
            column("id", "c1", ColumnType::Serial, key),
            column("email", "c2", ColumnType::Varchar, |c| {
                c.is_nullable = false;
                c.is_unique = true;
            }),
        ],
    );
    assert_eq!(
        generate_create_table(&users, Postgresql),
        "CREATE TABLE users (\n  id SERIAL PRIMARY KEY NOT NULL,\n  email VARCHAR(255) NOT NULL UNIQUE\n);"
    );
}

#[test]
fn a_mysql_table_has_auto_increment_and_its_engine() {
    let users = table(
        "users",
        "t1",
        vec![
            column("id", "c1", ColumnType::Serial, key),
            column("name", "c2", ColumnType::Varchar, required),
        ],
    );
    assert_eq!(
        generate_create_table(&users, Mysql),
        "CREATE TABLE users (\n  id INT NOT NULL AUTO_INCREMENT,\n  name VARCHAR(255) NOT NULL,\n  PRIMARY KEY (id)\n) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;"
    );
}

#[test]
fn a_sqlite_table_has_autoincrement() {
    let users = table(
        "users",
        "t1",
        vec![
            column("id", "c1", ColumnType::Serial, key),
            column("name", "c2", ColumnType::Text, plain),
        ],
    );
    assert_eq!(
        generate_create_table(&users, Sqlite),
        "CREATE TABLE users (\n  id INTEGER PRIMARY KEY AUTOINCREMENT,\n  name TEXT\n);"
    );
}

#[test]
fn a_table_with_no_column_is_an_empty_one() {
    let empty = table("empty_table", "t1", vec![]);
    assert_eq!(
        generate_create_table(&empty, Postgresql),
        "CREATE TABLE empty_table (\n);"
    );
    assert_eq!(
        generate_create_table(&empty, Sqlite),
        "CREATE TABLE empty_table (\n);"
    );
    assert_eq!(
        generate_create_table(&empty, Mysql),
        "CREATE TABLE empty_table (\n) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;"
    );
}

#[test]
fn a_sqlite_key_that_is_not_serial_is_a_table_constraint() {
    let users = table(
        "users",
        "t1",
        vec![
            column("id", "c1", ColumnType::Int, |c| {
                c.is_primary_key = true;
                c.is_nullable = false;
            }),
            column("name", "c2", ColumnType::Text, plain),
        ],
    );
    assert_eq!(
        generate_create_table(&users, Sqlite),
        "CREATE TABLE users (\n  id INTEGER NOT NULL,\n  name TEXT,\n  PRIMARY KEY (id)\n);"
    );
}

#[test]
fn a_key_is_an_alter_table_for_postgresql() {
    let (tables, links) = users_and_posts();
    assert_eq!(
        generate_foreign_keys(&links, &tables, Postgresql),
        "ALTER TABLE posts ADD CONSTRAINT fk_posts_user_id\n  FOREIGN KEY (user_id) REFERENCES users(id);"
    );
    assert_eq!(generate_foreign_keys(&links, &tables, Sqlite), "");
}

#[test]
fn tables_are_written_after_the_tables_their_keys_point_at() {
    let (mut tables, links) = users_and_posts();
    tables.reverse();
    let schema = DiagramSchema {
        tables,
        relationships: links,
    };
    let sql = generate_sql(&schema, Postgresql);
    assert!(sql.find("CREATE TABLE users") < sql.find("CREATE TABLE posts"));
    assert!(sql.ends_with("FOREIGN KEY (user_id) REFERENCES users(id);"));
}

#[test]
fn a_many_to_many_relation_is_a_junction_table() {
    let students = table(
        "students",
        "t1",
        vec![column("id", "c1", ColumnType::Serial, key)],
    );
    let courses = table(
        "courses",
        "t2",
        vec![column("id", "c2", ColumnType::Serial, key)],
    );
    let schema = DiagramSchema {
        tables: vec![students, courses],
        relationships: vec![relation(
            "r1",
            RelationKind::ManyToMany,
            ("t1", "c1"),
            ("t2", "c2"),
        )],
    };
    let sql = generate_sql(&schema, Postgresql);
    assert!(sql.contains("CREATE TABLE students_courses (\n  students_id INTEGER NOT NULL,\n  courses_id INTEGER NOT NULL,"));
    assert!(sql.contains("REFERENCES students(id)"));
    assert!(sql.contains("REFERENCES courses(id)"));
    assert!(!sql.contains("ALTER TABLE"));
}

#[test]
fn a_complete_postgresql_schema_has_its_tables_and_keys() {
    let users = table(
        "users",
        "t1",
        vec![
            column("id", "c1", ColumnType::Serial, key),
            column("email", "c4", ColumnType::Varchar, |c| {
                c.is_nullable = false;
                c.is_unique = true;
            }),
        ],
    );
    let posts = table(
        "posts",
        "t2",
        vec![
            column("id", "c2", ColumnType::Serial, key),
            column("user_id", "c3", ColumnType::Int, |c| {
                c.is_foreign_key = true;
                c.is_nullable = false;
            }),
            column("title", "c5", ColumnType::Varchar, required),
        ],
    );
    let schema = DiagramSchema {
        tables: vec![users, posts],
        relationships: vec![relation(
            "r1",
            RelationKind::OneToMany,
            ("t1", "c1"),
            ("t2", "c3"),
        )],
    };
    let sql = generate_sql(&schema, Postgresql);
    assert!(sql.contains("CREATE TABLE users"));
    assert!(sql.contains("CREATE TABLE posts"));
    assert!(sql.contains("FOREIGN KEY (user_id) REFERENCES users(id)"));
}

#[test]
fn a_schema_with_no_table_is_empty_sql() {
    assert_eq!(generate_sql(&DiagramSchema::default(), Postgresql), "");
}

#[test]
fn sqlite_keeps_its_keys_inside_the_table() {
    let (tables, links) = users_and_posts();
    let schema = DiagramSchema {
        tables,
        relationships: links,
    };
    let sql = generate_sql(&schema, Sqlite);
    assert!(!sql.contains("ALTER TABLE"));
    let posts = sql.split("CREATE TABLE posts").nth(1).unwrap();
    assert!(posts.contains("FOREIGN KEY (user_id) REFERENCES users(id)"));
    assert_eq!(
        sql,
        "CREATE TABLE users (\n  id INTEGER PRIMARY KEY AUTOINCREMENT\n);\n\nCREATE TABLE posts (\n  id INTEGER PRIMARY KEY AUTOINCREMENT,\n  user_id INTEGER NOT NULL,\n  FOREIGN KEY (user_id) REFERENCES users(id)\n);"
    );
}
