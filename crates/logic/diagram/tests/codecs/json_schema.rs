//! `main`'s `json-schema.spec.ts`, case by case, and the edges of what `main`
//! reads: the order of the definitions, a `required` that is not a list, and
//! the errors.

mod edges;

use logic_diagram::{ColumnType, ParseResult, RelationKind, SequentialMinters, parse_json_schema};
use serde_json::{Value, json};

pub(super) fn parse(schema: &Value) -> ParseResult {
    parse_json_schema(schema, &mut SequentialMinters::default()).unwrap()
}

fn user() -> Value {
    json!({"definitions": {"User": {"type": "object", "properties": {
        "email": {"type": "string"}, "id": {"type": "integer"}, "name": {"type": "string"}}}}})
}

#[test]
fn definitions_and_properties_are_tables_and_columns() {
    let result = parse(&user());
    assert_eq!(result.tables.len(), 1);
    assert_eq!(result.tables[0].name, "User");
    assert_eq!(result.tables[0].id, "t_1");
    assert_eq!(result.tables[0].columns.len(), 3);
    assert_eq!(result.tables[0].columns[0].id, "c_1");
}

#[test]
fn defs_stand_in_for_definitions() {
    let schema = json!({"$defs": {"Post": {"type": "object", "properties": {
        "id": {"type": "integer"}, "title": {"type": "string"}}}}});
    let result = parse(&schema);
    assert_eq!(result.tables.len(), 1);
    assert_eq!(result.tables[0].name, "Post");
}

#[test]
fn json_types_are_column_types() {
    let schema = json!({"definitions": {"Test": {"type": "object", "properties": {
        "active": {"type": "boolean"}, "count": {"type": "integer"}, "data": {"type": "object"},
        "name": {"type": "string"}, "score": {"type": "number"}, "tags": {"type": "array"},
        "free": {}, "other": {"type": "null"}, "listed": {"type": ["string"]}}}}});
    let columns = parse(&schema).tables.remove(0).columns;
    let of = |name: &str| {
        columns
            .iter()
            .find(|c| c.name == name)
            .unwrap()
            .column_type
            .clone()
    };
    assert_eq!(of("name"), ColumnType::Varchar);
    assert_eq!(of("count"), ColumnType::Int);
    assert_eq!(of("score"), ColumnType::Float);
    assert_eq!(of("active"), ColumnType::Boolean);
    assert_eq!(of("tags"), ColumnType::Json);
    assert_eq!(of("data"), ColumnType::Json);
    assert_eq!(of("free"), ColumnType::Text);
    assert_eq!(of("other"), ColumnType::Text);
    assert_eq!(of("listed"), ColumnType::Varchar);
}

fn posts_and_users(refs: &str) -> Value {
    json!({"definitions": {
        "Post": {"type": "object", "properties": {
            "author": {"$ref": refs}, "id": {"type": "integer"}, "title": {"type": "string"}}},
        "User": {"type": "object", "properties": {
            "id": {"type": "integer"}, "name": {"type": "string"}}}}})
}

#[test]
fn a_ref_is_a_foreign_key_and_a_relation() {
    for reference in ["#/definitions/User", "#/$defs/User", "x#/definitions/User"] {
        let result = parse(&posts_and_users(reference));
        assert_eq!(result.relationships.len(), 1, "{reference}");
        let relation = &result.relationships[0];
        let post = result.tables.iter().find(|t| t.name == "Post").unwrap();
        let user = result.tables.iter().find(|t| t.name == "User").unwrap();
        assert_eq!(relation.source_table_id, user.id);
        assert_eq!(relation.target_table_id, post.id);
        assert_eq!(relation.relation_type, RelationKind::OneToMany);
        let author = post.columns.iter().find(|c| c.name == "author").unwrap();
        assert!(author.constraints.is_foreign_key);
        assert_eq!(author.column_type, ColumnType::Int);
        assert_eq!(relation.source_column_id, user.columns[0].id, "the key");
        assert_eq!(relation.target_column_id, author.id);
    }
}

#[test]
fn a_ref_that_leads_nowhere_is_only_a_column() {
    for reference in [
        "#/definitions/Nope",
        "#/definitions/",
        "definitions/User",
        "#/defs/User",
        "",
    ] {
        let result = parse(&posts_and_users(reference));
        assert_eq!(result.relationships.len(), 0, "{reference:?}");
        assert_eq!(result.tables.len(), 2);
    }
}

#[test]
fn a_ref_reads_up_to_the_end_of_its_line() {
    let reference = "#/definitions/\n#/definitions/User";
    assert_eq!(parse(&posts_and_users(reference)).relationships.len(), 1);
    let reference = "#/definitions/User\n";
    assert_eq!(parse(&posts_and_users(reference)).relationships.len(), 1);
    let reference = "#/definitions/\u{2028}User";
    assert_eq!(parse(&posts_and_users(reference)).relationships.len(), 0);
}

#[test]
fn a_referenced_table_without_a_key_gives_its_first_column() {
    let schema = json!({"definitions": {
        "A": {"properties": {"to": {"$ref": "#/definitions/B"}}},
        "B": {"properties": {"first": {}, "second": {}}}}});
    let result = parse(&schema);
    assert_eq!(result.relationships[0].source_column_id, "c_2");
    let empty = json!({"definitions": {
        "A": {"properties": {"to": {"$ref": "#/definitions/B"}}}, "B": {}}});
    assert_eq!(parse(&empty).relationships.len(), 0);
}

#[test]
fn required_names_are_not_nullable() {
    let schema = json!({"definitions": {"User": {"type": "object", "properties": {
        "email": {"type": "string"}, "id": {"type": "integer"}, "bio": {"type": "string"}},
        "required": ["id", "email"]}}});
    let columns = parse(&schema).tables.remove(0).columns;
    let nullable = |name: &str| {
        columns
            .iter()
            .find(|c| c.name == name)
            .unwrap()
            .constraints
            .is_nullable
    };
    assert!(!nullable("id"));
    assert!(!nullable("email"));
    assert!(nullable("bio"));
}

#[test]
fn a_required_text_is_a_set_of_its_letters() {
    let schema = json!({"definitions": {"A": {"properties": {
        "a": {}, "b": {}, "ab": {}, "😀": {}}, "required": "a😀"}}});
    let columns = parse(&schema).tables.remove(0).columns;
    let nullable: Vec<bool> = columns.iter().map(|c| c.constraints.is_nullable).collect();
    assert_eq!(nullable, [false, true, true, false]);
    let none = json!({"definitions": {"A": {"properties": {"a": {}}, "required": null}}});
    assert!(parse(&none).tables[0].columns[0].constraints.is_nullable);
}

#[test]
fn id_is_the_primary_key_and_not_nullable_nor_repeated() {
    let columns = parse(&user()).tables.remove(0).columns;
    let id = columns.iter().find(|c| c.name == "id").unwrap();
    assert!(id.constraints.is_primary_key);
    assert!(id.constraints.is_unique);
    assert!(!id.constraints.is_nullable);
}
