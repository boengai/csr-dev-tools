//! The cases of `main`'s `src/utils/graphql-schema-viewer.spec.ts`, each with
//! its own input and expected output, and the places the port reads the SDL
//! its own way. `tests/javascript.rs` holds the port to `graphql-js` over a
//! corpus.

use std::cmp::Ordering;

use super::*;

mod sdl;
mod syntax;

use sdl::COMPREHENSIVE_SDL;

/// The names in the order of their bytes, which `localeCompare` gives the
/// spec's capitalised names too.
fn by_bytes(a: &str, b: &str) -> Ordering {
    a.cmp(b)
}

fn parse(sdl: &str) -> SchemaInfo {
    parse_schema(sdl, by_bytes).unwrap()
}

fn comprehensive() -> SchemaInfo {
    parse(COMPREHENSIVE_SDL)
}

fn named<'a>(schema: &'a SchemaInfo, name: &str) -> &'a TypeInfo {
    schema.types.iter().find(|info| info.name == name).unwrap()
}

fn field<'a>(info: &'a TypeInfo, name: &str) -> &'a FieldInfo {
    info.fields
        .as_ref()
        .unwrap()
        .iter()
        .find(|field| field.name == name)
        .unwrap()
}

fn names(schema: &SchemaInfo) -> Vec<&str> {
    schema.types.iter().map(|info| info.name.as_str()).collect()
}

/// should parse valid SDL with all type kinds
#[test]
fn it_parses_valid_sdl_with_all_type_kinds() {
    let schema = comprehensive();
    for name in [
        "Query",
        "Mutation",
        "User",
        "Post",
        "Node",
        "SearchResult",
        "Role",
        "PostStatus",
        "CreateUserInput",
        "DateTime",
    ] {
        assert!(names(&schema).contains(&name), "{name}");
    }
}

/// should categorize types by kind correctly
#[test]
fn it_categorizes_types_by_kind() {
    let schema = comprehensive();
    let kind = |name| named(&schema, name).kind;
    assert_eq!(kind("User"), TypeKind::Object);
    assert_eq!(kind("Node"), TypeKind::Interface);
    assert_eq!(kind("SearchResult"), TypeKind::Union);
    assert_eq!(kind("Role"), TypeKind::Enum);
    assert_eq!(kind("CreateUserInput"), TypeKind::Input);
    assert_eq!(kind("DateTime"), TypeKind::Scalar);
}

/// should return error for invalid SDL with line number
#[test]
fn it_returns_an_error_with_a_line_for_invalid_sdl() {
    let error = parse_schema("\ntype Query {\n  user(: User\n}", by_bytes).unwrap_err();
    assert!(error.to_string().to_lowercase().contains("line"), "{error}");
    assert!(
        matches!(error, ParseError::Located { line: 3, .. }),
        "{error:?}"
    );
}

/// should filter out built-in types
#[test]
fn it_filters_out_built_in_types() {
    let schema = comprehensive();
    for name in [
        "__Schema",
        "__Type",
        "__Directive",
        "String",
        "Int",
        "Float",
        "Boolean",
        "ID",
    ] {
        assert!(!names(&schema).contains(&name), "{name}");
    }
}

/// should extract fields with arguments, non-null, and list markers
#[test]
fn it_extracts_fields_with_arguments_non_null_and_list_markers() {
    let schema = comprehensive();
    let users = field(named(&schema, "Query"), "users");
    assert!(users.is_list);
    assert!(users.is_non_null);
    assert_eq!(users.type_name, "User");
    let limit = users.args.iter().find(|arg| arg.name == "limit").unwrap();
    assert_eq!(limit.type_name, "Int");
    assert_eq!(limit.default_value.as_deref(), Some("10"));
}

/// should extract descriptions
#[test]
fn it_extracts_descriptions() {
    let schema = comprehensive();
    assert_eq!(
        named(&schema, "User").description.as_deref(),
        Some("A user in the system")
    );
}

/// should extract enum values with descriptions and deprecation reasons
#[test]
fn it_extracts_enum_values_with_descriptions_and_deprecation_reasons() {
    let schema = comprehensive();
    let values = named(&schema, "PostStatus").enum_values.as_ref().unwrap();
    assert_eq!(values.len(), 3);
    let archived = values
        .iter()
        .find(|value| value.name == "ARCHIVED")
        .unwrap();
    assert_eq!(
        archived.deprecation_reason.as_deref(),
        Some("Use DRAFT instead")
    );
    assert_eq!(archived.description.as_deref(), Some("Use DRAFT instead"));
}

/// should extract interface implementations and union possible types
#[test]
fn it_extracts_interface_implementations_and_union_possible_types() {
    let schema = comprehensive();
    assert!(
        named(&schema, "User")
            .interfaces
            .as_ref()
            .unwrap()
            .contains(&"Node".to_owned())
    );
    let possible = named(&schema, "SearchResult")
        .possible_types
        .as_ref()
        .unwrap();
    assert!(possible.contains(&"User".to_owned()));
    assert!(possible.contains(&"Post".to_owned()));
}

/// should extract query/mutation/subscription root type names
#[test]
fn it_extracts_the_root_type_names() {
    let schema = comprehensive();
    assert_eq!(schema.query_type_name.as_deref(), Some("Query"));
    assert_eq!(schema.mutation_type_name.as_deref(), Some("Mutation"));
    assert_eq!(schema.subscription_type_name, None);
}

/// should return error for empty string input
#[test]
fn it_returns_an_error_for_an_empty_string() {
    let error = parse_schema("", by_bytes).unwrap_err();
    assert_eq!(error, ParseError::Empty);
    assert_eq!(error.to_string(), "Input is empty");
}

/// should return error for whitespace-only input
#[test]
fn it_returns_an_error_for_whitespace_only_input() {
    let error = parse_schema("   \n  ", by_bytes).unwrap_err();
    assert_eq!(error.to_string(), "Input is empty");
}

/// should extract input object fields correctly
#[test]
fn it_extracts_input_object_fields() {
    let schema = comprehensive();
    let input = named(&schema, "CreateUserInput");
    assert_eq!(input.kind, TypeKind::Input);
    let fields = input.input_fields.as_ref().unwrap();
    assert_eq!(fields.len(), 3);
    let name = fields.iter().find(|field| field.name == "name").unwrap();
    assert_eq!(name.type_name, "String");
    assert!(name.is_non_null);
    let role = fields.iter().find(|field| field.name == "role").unwrap();
    assert_eq!(role.type_name, "Role");
}

/// should sort types alphabetically
#[test]
fn it_sorts_types_alphabetically() {
    let schema = comprehensive();
    let mut sorted = names(&schema);
    sorted.sort_unstable();
    assert_eq!(names(&schema), sorted);
}

/// The sort is the caller's: the browser's `localeCompare`.
#[test]
fn it_sorts_types_as_the_caller_orders_them() {
    let schema = parse_schema(
        "type B { a: Int } type A { a: Int } type C { a: Int }",
        |a, b| b.cmp(a),
    )
    .unwrap();
    assert_eq!(names(&schema), ["C", "B", "A"]);
}

/// should set typeKind to the actual kind of the referenced type
#[test]
fn it_sets_the_type_kind_to_the_kind_of_the_referenced_type() {
    let schema = comprehensive();
    let user = named(&schema, "User");
    assert_eq!(field(user, "role").type_kind, TypeKind::Enum);
    assert_eq!(field(user, "posts").type_kind, TypeKind::Object);
    assert_eq!(field(user, "id").type_kind, TypeKind::Scalar);
}

/// should preserve formattedType from GraphQL type toString
#[test]
fn it_preserves_the_formatted_type() {
    let schema = comprehensive();
    let query = named(&schema, "Query");
    assert_eq!(field(query, "users").formatted_type, "[User!]!");
    assert_eq!(field(query, "user").formatted_type, "User");
    assert_eq!(
        field(named(&schema, "Post"), "tags").formatted_type,
        "[String!]"
    );
    let limit = field(query, "users")
        .args
        .iter()
        .find(|arg| arg.name == "limit")
        .unwrap();
    assert_eq!(limit.formatted_type, "Int");
}

/// A directive with thirty thousand arguments is checked against thirty
/// thousand declared ones in one pass: a scan of the list for each would be nearly a
/// billion steps.
#[test]
fn a_directive_with_many_arguments_is_checked_in_linear_time() {
    let count = 30_000;
    let declared: Vec<String> = (0..count).map(|i| format!("a{i}: Int")).collect();
    let given: Vec<String> = (0..count).map(|i| format!("a{i}: {i}")).collect();
    let sdl = format!(
        "directive @d({}) on OBJECT type A @d({}) {{ a: Int }}",
        declared.join(", "),
        given.join(", ")
    );
    assert_eq!(parse(&sdl).types.len(), 1);
    let wrong = sdl.replace("@d(a0: 0", "@d(b0: 0");
    assert_eq!(parse_schema(&wrong, by_bytes), Err(ParseError::Invalid));
}
