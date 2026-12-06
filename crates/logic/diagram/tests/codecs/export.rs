//! `main`'s `typescript.spec.ts` and `mermaid.spec.ts`, case by case, and the
//! names the two rewrite.

use logic_diagram::{
    ColumnType, DiagramSchema, RelationKind, generate_mermaid, generate_typescript,
};

use crate::build::{column, key, plain, relation, required, table};

fn one_table(name: &str, columns: Vec<logic_diagram::TableColumn>) -> DiagramSchema {
    DiagramSchema {
        tables: vec![table(name, "t1", columns)],
        relationships: vec![],
    }
}

#[test]
fn typescript_is_a_type_for_each_table() {
    let schema = one_table(
        "users",
        vec![
            column("id", "c1", ColumnType::Int, key),
            column("email", "c2", ColumnType::Varchar, plain),
        ],
    );
    assert_eq!(
        generate_typescript(&schema),
        "export type Users = {\n  id: number\n  email: string | null\n}"
    );
}

#[test]
fn typescript_types_are_the_ones_of_the_column_types() {
    let want = [
        (ColumnType::Int, "number"),
        (ColumnType::Bigint, "number"),
        (ColumnType::Serial, "number"),
        (ColumnType::Float, "number"),
        (ColumnType::Decimal, "number"),
        (ColumnType::Varchar, "string"),
        (ColumnType::Text, "string"),
        (ColumnType::Uuid, "string"),
        (ColumnType::Boolean, "boolean"),
        (ColumnType::Date, "Date"),
        (ColumnType::Timestamp, "Date"),
        (ColumnType::Json, "Record<string, unknown>"),
        (ColumnType::Blob, "Uint8Array"),
        (ColumnType::Other("CHAR".to_owned()), "undefined"),
    ];
    for (column_type, expected) in want {
        let schema = one_table(
            "test_table",
            vec![column("col", "c1", column_type, required)],
        );
        assert!(generate_typescript(&schema).contains(&format!("  col: {expected}\n")));
    }
}

#[test]
fn typescript_properties_are_camel_case() {
    let schema = one_table(
        "posts",
        vec![
            column("created_at", "c1", ColumnType::Timestamp, required),
            column("user_profile_id", "c2", ColumnType::Int, required),
            column("a__b_C_1_é_", "c3", ColumnType::Int, required),
        ],
    );
    let text = generate_typescript(&schema);
    assert!(text.contains("  createdAt: Date\n"));
    assert!(text.contains("  userProfileId: number\n"));
    assert!(text.contains("  a_B_C_1_é_: number\n"));
}

#[test]
fn typescript_nullable_columns_are_a_union_with_null() {
    let schema = one_table(
        "profiles",
        vec![
            column("bio", "c1", ColumnType::Text, plain),
            column("name", "c2", ColumnType::Varchar, required),
        ],
    );
    let text = generate_typescript(&schema);
    assert!(text.contains("bio: string | null"));
    assert!(text.contains("name: string\n"));
    assert!(!text.contains("name: string | null"));
}

#[test]
fn typescript_table_names_are_pascal_case() {
    let names = [
        ("empty_table", "EmptyTable"),
        ("user_profiles", "UserProfiles"),
        ("USER-NAME", "UserName"),
        ("  lead", "Lead"),
        ("a\t\u{a0}b", "AB"),
        ("x__y", "XY"),
        ("ßeta", "SSeta"),
        ("😀FACE", "😀face"),
        ("a\u{85}b", "A\u{85}b"),
        ("Σίσυφος ΣΑΣ", "ΣίσυφοςΣας"),
        ("_", ""),
    ];
    for (name, pascal) in names {
        let text = generate_typescript(&one_table(name, vec![]));
        assert_eq!(text, format!("export type {pascal} = {{\n}}"), "{name:?}");
    }
}

#[test]
fn typescript_types_are_apart_by_a_blank_line_and_none_is_empty() {
    let (tables, _) = crate::build::users_and_posts();
    let schema = DiagramSchema {
        tables,
        relationships: vec![],
    };
    let text = generate_typescript(&schema);
    assert!(text.contains("}\n\nexport type Posts = {"));
    assert_eq!(generate_typescript(&DiagramSchema::default()), "");
}

#[test]
fn mermaid_is_an_entity_for_each_table() {
    let schema = one_table(
        "users",
        vec![
            column("id", "c1", ColumnType::Int, key),
            column("email", "c2", ColumnType::Varchar, plain),
            column("owner", "c3", ColumnType::Int, |c| c.is_foreign_key = true),
            column("both", "c4", ColumnType::Int, |c| {
                c.is_foreign_key = true;
                c.is_primary_key = true;
            }),
        ],
    );
    assert_eq!(
        generate_mermaid(&schema),
        "erDiagram\n  USERS {\n    int id PK\n    varchar email\n    int owner FK\n    int both PK\n  }"
    );
    assert_eq!(generate_mermaid(&DiagramSchema::default()), "");
}

#[test]
fn mermaid_relations_have_the_notation_of_their_kind() {
    let kinds = [
        (RelationKind::OneToMany, "USERS ||--o{ POSTS : \"has\""),
        (RelationKind::OneToOne, "USERS ||--|| POSTS : \"has\""),
        (RelationKind::ManyToMany, "USERS }o--o{ POSTS : \"has\""),
        (
            RelationKind::Other("weird".to_owned()),
            "USERS undefined POSTS : \"has\"",
        ),
    ];
    for (kind, line) in kinds {
        let (tables, _) = crate::build::users_and_posts();
        let schema = DiagramSchema {
            tables,
            relationships: vec![relation("r1", kind, ("t1", "c1"), ("t2", "c3"))],
        };
        assert!(
            generate_mermaid(&schema).ends_with(&format!("  }}\n  {line}")),
            "{line}"
        );
    }
}

#[test]
fn mermaid_leaves_out_a_relation_whose_table_is_missing_or_has_no_name() {
    let (mut tables, _) = crate::build::users_and_posts();
    let links = vec![
        relation("r1", RelationKind::OneToMany, ("t1", "c1"), ("gone", "c3")),
        relation("r2", RelationKind::OneToMany, ("gone", "c1"), ("t2", "c3")),
    ];
    let schema = DiagramSchema {
        tables: tables.clone(),
        relationships: links.clone(),
    };
    assert!(!generate_mermaid(&schema).contains("has"));
    tables[0].name = String::new();
    let schema = DiagramSchema {
        tables,
        relationships: vec![relation(
            "r1",
            RelationKind::OneToMany,
            ("t1", "c1"),
            ("t2", "c3"),
        )],
    };
    assert!(!generate_mermaid(&schema).contains("has"));
}

#[test]
fn mermaid_entity_names_are_upper_case_with_underscores_for_white_space() {
    let names = [
        ("my table", "MY_TABLE"),
        ("a \t\n b", "A_B"),
        ("ßeta", "SSETA"),
        ("a\u{a0}b\u{feff}c", "A_B_C"),
        ("a\u{85}b", "A\u{85}B"),
        (" x ", "_X_"),
    ];
    for (name, entity) in names {
        let text = generate_mermaid(&one_table(name, vec![]));
        assert_eq!(text, format!("erDiagram\n  {entity} {{\n  }}"), "{name:?}");
    }
}

#[test]
fn mermaid_names_a_table_by_the_last_one_of_its_id() {
    let (mut tables, _) = crate::build::users_and_posts();
    tables[1].id = "t1".to_owned();
    let schema = DiagramSchema {
        relationships: vec![relation(
            "r",
            RelationKind::OneToOne,
            ("t1", "c1"),
            ("t1", "c3"),
        )],
        tables,
    };
    assert!(generate_mermaid(&schema).ends_with("  POSTS ||--|| POSTS : \"has\""));
}
