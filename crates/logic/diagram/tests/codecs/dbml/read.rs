//! The DBML that is read.

use logic_diagram::{
    ColumnType, DbmlError, ParseResult, Position, RelationKind, SequentialMinters, generate_dbml,
    parse_dbml,
};

fn read(text: &str) -> ParseResult {
    parse_dbml(text, &mut SequentialMinters::default())
}

fn error_of(line: u32, message: &str) -> DbmlError {
    DbmlError {
        line,
        message: message.to_owned(),
    }
}

#[test]
fn no_text_reads_nothing() {
    for text in ["", "  \n\n "] {
        let result = read(text);
        assert_eq!(
            result.tables.len() + result.relationships.len() + result.errors.len(),
            0
        );
    }
}

#[test]
fn a_table_is_read_with_its_columns() {
    let result =
        read("Table users {\n  id serial [pk]\n  name varchar [not null]\n  bio text [null]\n}");
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.tables.len(), 1);
    let table = &result.tables[0];
    assert_eq!((table.id.as_str(), table.name.as_str()), ("t_1", "users"));
    let columns: Vec<(&str, &str, &ColumnType)> = table
        .columns
        .iter()
        .map(|c| (c.id.as_str(), c.name.as_str(), &c.column_type))
        .collect();
    assert_eq!(
        columns,
        [
            ("c_1", "id", &ColumnType::Serial),
            ("c_2", "name", &ColumnType::Varchar),
            ("c_3", "bio", &ColumnType::Text),
        ]
    );
    assert!(table.columns[0].constraints.is_primary_key);
    assert!(!table.columns[0].constraints.is_nullable);
    assert!(!table.columns[1].constraints.is_nullable);
    assert!(table.columns[2].constraints.is_nullable);
}

#[test]
fn a_column_with_no_brackets_is_nullable_and_an_empty_pair_is_the_same() {
    for text in ["Table t {\n  a int\n}", "Table t {\n  a int []\n}"] {
        let flags = &read(text).tables[0].columns[0].constraints;
        assert!(flags.is_nullable && !flags.is_unique && !flags.is_primary_key);
    }
    let flags = &read("Table t {\n  a int [unique]\n}").tables[0].columns[0].constraints;
    assert!(flags.is_unique && !flags.is_nullable);
}

#[test]
fn unique_is_read() {
    let result = read("Table users {\n  email varchar [unique]\n}");
    assert!(result.tables[0].columns[0].constraints.is_unique);
}

const USERS_AND_POSTS: &str = "Table users {\n  id int [pk]\n}\n\nTable posts {\n  id int [pk]\n  user_id int [not null]\n}\n\n";

#[test]
fn a_ref_line_is_a_relation() {
    let result = read(&format!("{USERS_AND_POSTS}Ref: users.id < posts.user_id"));
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.relationships.len(), 1);
    let link = &result.relationships[0];
    assert_eq!(link.relation_type, RelationKind::OneToMany);
    assert_eq!(link.id, "r_1");
    assert_eq!(
        (
            link.source_table_id.as_str(),
            link.source_column_id.as_str(),
            link.target_table_id.as_str(),
            link.target_column_id.as_str()
        ),
        ("t_1", "c_1", "t_2", "c_3")
    );
}

#[test]
fn the_symbol_is_the_kind_and_a_greater_than_turns_the_ends() {
    let cases = [
        ("users.id - posts.user_id", RelationKind::OneToOne, "t_1"),
        ("users.id <> posts.user_id", RelationKind::ManyToMany, "t_1"),
        ("posts.user_id > users.id", RelationKind::OneToMany, "t_1"),
        ("users.id < posts.user_id", RelationKind::OneToMany, "t_1"),
        ("USERS.ID<posts.USER_ID", RelationKind::OneToMany, "t_1"),
    ];
    for (text, kind, source) in cases {
        let result = read(&format!("{USERS_AND_POSTS}Ref: {text}"));
        assert_eq!(result.relationships.len(), 1, "{text}");
        assert_eq!(result.relationships[0].relation_type, kind, "{text}");
        assert_eq!(result.relationships[0].source_table_id, source, "{text}");
        assert_eq!(result.relationships[0].target_table_id, "t_2", "{text}");
    }
}

#[test]
fn an_unclosed_table_is_an_error_and_is_kept() {
    let result = read("Table users {\n  id int [pk]\n  name varchar");
    assert_eq!(
        result.errors,
        [error_of(1, "Unclosed Table block: \"users\"")]
    );
    assert_eq!(result.tables.len(), 1);
    assert_eq!(result.tables[0].columns.len(), 2);
}

#[test]
fn a_column_that_cannot_be_read_is_an_error_with_its_line() {
    let unknown = read("Table users {\n  id serial [pk]\n  data unknowntype\n}");
    assert_eq!(
        unknown.errors,
        [error_of(
            3,
            "Unknown type \"unknowntype\" for column \"data\""
        )]
    );
    assert_eq!(unknown.tables[0].columns.len(), 1);
    let bare = read("Table users {\n  lonely\n  [pk]\n}");
    assert_eq!(
        bare.errors,
        [
            error_of(2, "Invalid column definition: \"lonely\""),
            error_of(3, "Invalid column definition: \"[pk]\""),
        ]
    );
}

#[test]
fn a_ref_that_cannot_be_read_is_an_error() {
    assert_eq!(
        read("Ref: broken syntax").errors,
        [error_of(1, "Invalid Ref syntax: \"Ref: broken syntax\"")]
    );
}

#[test]
fn a_ref_to_nothing_is_an_error_with_its_line() {
    let table = read(&format!("{USERS_AND_POSTS}Ref: users.id < ghost.id"));
    assert_eq!(table.errors, [error_of(10, "Ref references unknown table")]);
    let column = read(&format!(
        "{USERS_AND_POSTS}\nRef: users.zzz < posts.id\nRef: users.id < posts.nope"
    ));
    assert_eq!(
        column.errors,
        [
            error_of(11, "Ref references unknown column"),
            error_of(12, "Ref references unknown column"),
        ]
    );
    assert_eq!(column.relationships.len(), 0);
}

#[test]
fn a_line_outside_a_table_is_an_error() {
    let result = read("Enum x {\n}\ngarbage here");
    assert_eq!(
        result.errors,
        [
            error_of(1, "Unexpected: \"Enum x {\""),
            error_of(2, "Unexpected: \"}\""),
            error_of(3, "Unexpected: \"garbage here\"")
        ]
    );
}

#[test]
fn comments_are_skipped() {
    let result = read(
        "// This is a comment\nTable users {\n  id int [pk]\n  // Another comment\n  -- and another\n  name varchar\n}",
    );
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.tables[0].columns.len(), 2);
}

#[test]
fn the_brace_may_be_on_the_next_line_and_a_header_may_open_a_new_table() {
    let result = read("Table users\n{\n  id int\n}");
    assert_eq!(result.errors.len(), 0);
    assert_eq!(result.tables[0].columns.len(), 1);
    // A table with no brace yet takes any line, and a new header drops it.
    let dropped = read("Table a\n  junk\nTable b {\n  x int\n}");
    assert_eq!(dropped.errors.len(), 0);
    assert_eq!(dropped.tables.len(), 1);
    assert_eq!(dropped.tables[0].name, "b");
    let unopened = read("Table a\n  junk");
    assert_eq!(
        unopened.errors,
        [error_of(1, "Unclosed Table block: \"a\"")]
    );
}

#[test]
fn tables_get_ids_in_order_and_a_grid_of_positions() {
    let text = ["a", "b", "c", "d"]
        .map(|name| format!("Table {name} {{\n  id int [pk]\n}}"))
        .join("\n\n");
    let result = read(&text);
    let positions: Vec<Position> = result.tables.iter().map(|t| t.position).collect();
    assert_eq!(
        positions,
        [(0.0, 0.0), (600.0, 0.0), (1200.0, 0.0), (0.0, 550.0)].map(|(x, y)| Position { x, y })
    );
    let ids: Vec<&str> = result.tables.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["t_1", "t_2", "t_3", "t_4"]);
}

#[test]
fn an_inline_ref_is_a_relation_from_the_table_it_names() {
    let result = read(
        "Table users {\n  id int [pk]\n}\n\nTable posts {\n  id int [pk]\n  user_id int [ref: > users.id]\n}",
    );
    assert_eq!(result.relationships.len(), 1);
    let link = &result.relationships[0];
    assert_eq!(
        (link.relation_type.clone(), link.id.as_str()),
        (RelationKind::OneToMany, "r_1")
    );
    assert_eq!(
        (link.source_table_id.as_str(), link.target_table_id.as_str()),
        ("t_1", "t_2")
    );
    assert!(result.tables[1].columns[1].constraints.is_foreign_key);
}

#[test]
fn a_ref_line_is_made_before_an_inline_ref() {
    let result = read(
        "Table users {\n  id int [pk]\n}\nTable posts {\n  user_id int [ref: > users.id]\n}\nRef: users.id - posts.user_id",
    );
    let kinds: Vec<(&str, &RelationKind)> = result
        .relationships
        .iter()
        .map(|r| (r.id.as_str(), &r.relation_type))
        .collect();
    assert_eq!(
        kinds,
        [
            ("r_1", &RelationKind::OneToOne),
            ("r_2", &RelationKind::OneToMany)
        ]
    );
}

#[test]
fn generated_dbml_reads_back_to_the_same_diagram() {
    let text = "Table users {\n  id serial [pk]\n  name varchar [not null]\n}\n\nTable posts {\n  id serial [pk]\n  user_id int [not null]\n}\n\nRef: users.id < posts.user_id";
    let parsed = read(text);
    assert_eq!(parsed.errors.len(), 0);
    assert_eq!(parsed.tables.len(), 2);
    assert_eq!(parsed.relationships.len(), 1);
    assert_eq!(
        parsed.relationships[0].relation_type,
        RelationKind::OneToMany
    );
    let regenerated = generate_dbml(&parsed.schema());
    assert_eq!(regenerated, text);
}

#[test]
fn the_last_bracket_that_closes_the_line_holds_the_constraints() {
    let result = read("Table t {\n  a int [] [pk]\n  b int [x] [unique]\n}");
    // The brackets that count are the last ones; `[]` and `[x]` stay in the text before them.
    assert_eq!(result.errors.len(), 0);
    let first = &result.tables[0].columns[0].constraints;
    assert!(first.is_primary_key && !first.is_unique);
    let second = &result.tables[0].columns[1].constraints;
    assert!(second.is_unique && !second.is_primary_key);
}

#[test]
fn a_line_that_is_only_brackets_has_no_name_before_them() {
    let result = read("Table t {\n  [a b]\n  [pk]\n}");
    assert_eq!(
        result.errors,
        [
            error_of(2, "Unknown type \"b]\" for column \"[a\""),
            error_of(3, "Invalid column definition: \"[pk]\""),
        ]
    );
}

#[test]
fn not_null_after_null_makes_the_column_required_and_null_after_not_null_nullable() {
    let result = read("Table t {\n  a int [null, not null]\n  b int [not null, null]\n}");
    let flags: Vec<bool> = result.tables[0]
        .columns
        .iter()
        .map(|c| c.constraints.is_nullable)
        .collect();
    assert_eq!(flags, [false, true]);
}
