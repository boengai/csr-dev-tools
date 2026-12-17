//! The DBML that is written.

use logic_diagram::{ColumnType, DiagramSchema, RelationKind, generate_dbml};

use crate::build::{column, key, plain, relation, required, table};

#[test]
fn a_schema_with_no_table_is_empty_text() {
    assert_eq!(generate_dbml(&DiagramSchema::default()), "");
}

#[test]
fn a_table_is_a_block_of_its_columns() {
    let users = table(
        "users",
        "t1",
        vec![
            column("id", "c1", ColumnType::Serial, key),
            column("name", "c2", ColumnType::Varchar, required),
        ],
    );
    let schema = DiagramSchema {
        tables: vec![users],
        relationships: vec![],
    };
    assert_eq!(
        generate_dbml(&schema),
        "Table users {\n  id serial [pk]\n  name varchar [not null]\n}"
    );
}

#[test]
fn nullable_and_unique_are_tags() {
    let profiles = table(
        "profiles",
        "t1",
        vec![
            column("bio", "c1", ColumnType::Text, plain),
            column("email", "c2", ColumnType::Varchar, |c| {
                c.is_unique = true;
                c.is_nullable = false;
            }),
            column("nick", "c3", ColumnType::Varchar, |c| c.is_unique = true),
        ],
    );
    let schema = DiagramSchema {
        tables: vec![profiles],
        relationships: vec![],
    };
    assert_eq!(
        generate_dbml(&schema),
        "Table profiles {\n  bio text [null]\n  email varchar [unique, not null]\n  nick varchar [unique, null]\n}"
    );
}

fn users_and_posts() -> DiagramSchema {
    let users = table(
        "users",
        "t1",
        vec![column("id", "c1", ColumnType::Serial, key)],
    );
    let posts = table(
        "posts",
        "t2",
        vec![
            column("id", "c2", ColumnType::Serial, key),
            column("user_id", "c3", ColumnType::Int, required),
            column("profile_id", "c4", ColumnType::Int, required),
        ],
    );
    DiagramSchema {
        tables: vec![users, posts],
        relationships: vec![
            relation("r1", RelationKind::OneToMany, ("t1", "c1"), ("t2", "c3")),
            relation("r2", RelationKind::OneToOne, ("t1", "c1"), ("t2", "c4")),
            relation("r3", RelationKind::ManyToMany, ("t1", "c1"), ("t2", "c2")),
            relation(
                "r4",
                RelationKind::Other("weird".to_owned()),
                ("t1", "c1"),
                ("t2", "c2"),
            ),
        ],
    }
}

#[test]
fn a_relation_is_a_ref_with_the_symbol_of_its_kind() {
    let text = generate_dbml(&users_and_posts());
    let refs: Vec<&str> = text.split("\n\n").skip(2).collect();
    assert_eq!(
        refs,
        [
            "Ref: users.id < posts.user_id",
            "Ref: users.id - posts.profile_id",
            "Ref: users.id <> posts.id",
            "Ref: users.id undefined posts.id",
        ]
    );
}

#[test]
fn a_relation_whose_end_is_missing_or_has_no_name_is_left_out() {
    let mut schema = users_and_posts();
    schema.relationships = vec![
        relation("r1", RelationKind::OneToMany, ("gone", "c1"), ("t2", "c3")),
        relation("r2", RelationKind::OneToMany, ("t1", "c1"), ("t2", "nope")),
        relation("r3", RelationKind::OneToMany, ("t1", "c1"), ("gone", "c3")),
        relation("r4", RelationKind::OneToMany, ("t1", "nope"), ("t2", "c3")),
    ];
    assert_eq!(generate_dbml(&schema).split("\n\n").count(), 2);
    for named in 0..4 {
        let mut schema = users_and_posts();
        schema.relationships.truncate(1);
        match named {
            0 => schema.tables[0].name = String::new(),
            1 => schema.tables[1].name = String::new(),
            2 => schema.tables[0].columns[0].name = String::new(),
            _ => schema.tables[1].columns[1].name = String::new(),
        }
        assert_eq!(generate_dbml(&schema).split("\n\n").count(), 2, "{named}");
    }
}

#[test]
fn of_two_tables_with_one_id_the_last_names_the_ends() {
    let mut schema = users_and_posts();
    schema.relationships.truncate(1);
    schema.tables.push(table(
        "people",
        "t1",
        vec![column("pid", "c1", ColumnType::Int, plain)],
    ));
    let text = generate_dbml(&schema);
    assert!(text.ends_with("Ref: people.pid < posts.user_id"));
}

#[test]
fn a_type_that_is_not_known_is_in_lower_case() {
    let odd = table(
        "t",
        "t1",
        vec![column(
            "c",
            "c1",
            ColumnType::from_text("Mixed Case"),
            plain,
        )],
    );
    let schema = DiagramSchema {
        tables: vec![odd],
        relationships: vec![],
    };
    assert_eq!(
        generate_dbml(&schema),
        "Table t {\n  c mixed case [null]\n}"
    );
}
