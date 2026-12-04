//! The Tool's entry, what the browser leaves and leads to, and how the SDL is
//! read.

use logic_graphql_schema::{TypeInfo, parse_schema};

use super::*;
use crate::browse::{filtered, navigate};
use crate::viewer::read;

#[test]
fn the_entry_returns_the_custom_frames_view() {
    assert!(GraphqlSchemaViewerEntry(()).into_element().is_ok());
}

fn types(sdl: &str) -> Vec<TypeInfo> {
    parse_schema(sdl, Ord::cmp).unwrap().types
}

const SDL: &str = "type Query { user(id: ID!): User, Search: Int }
type User { id: ID!, Name: String }
enum Role { ADMIN, moderator }
input Filter { Email: String }
scalar DateTime";

fn names<'a>(types: &[&'a TypeInfo]) -> Vec<&'a str> {
    types.iter().map(|info| info.name.as_str()).collect()
}

/// `main`: no filter leaves every type, and a filter leaves the types whose own
/// name has it, or one of their fields, input fields or enum values, in any
/// case.
#[test]
fn the_filter_leaves_a_type_by_its_name_or_by_what_it_holds() {
    let types = types(SDL);
    assert_eq!(
        names(&filtered(&types, "")),
        ["DateTime", "Filter", "Query", "Role", "User"]
    );
    assert_eq!(names(&filtered(&types, "date")), ["DateTime"]);
    assert_eq!(names(&filtered(&types, "USER")), ["Query", "User"]);
    assert_eq!(names(&filtered(&types, "search")), ["Query"]);
    assert_eq!(names(&filtered(&types, "name")), ["User"]);
    assert_eq!(names(&filtered(&types, "email")), ["Filter"]);
    assert_eq!(names(&filtered(&types, "MODERATOR")), ["Role"]);
    assert_eq!(names(&filtered(&types, "nothing like it")), [] as [&str; 0]);
}

/// A type is not left for its field's type, its arguments or its descriptions.
#[test]
fn the_filter_reads_names_alone() {
    let types = types("\"\"\"Mentions Zebra\"\"\" type A { b(zed: Int): Zebra } type Zebra");
    assert_eq!(names(&filtered(&types, "zed")), [] as [&str; 0]);
    assert_eq!(names(&filtered(&types, "zebra")), ["Zebra"]);
}

/// A reference leads to the type under its lists and non-nulls, if the schema
/// defines it.
#[test]
fn a_reference_leads_to_its_type() {
    let types = types(SDL);
    assert_eq!(navigate(&types, "User"), Some("User"));
    assert_eq!(navigate(&types, "[User!]!"), Some("User"));
    assert_eq!(navigate(&types, "[[Role]]"), Some("Role"));
    assert_eq!(
        navigate(&types, "ID!"),
        None,
        "a built-in scalar is not listed"
    );
    assert_eq!(navigate(&types, "Missing"), None);
    assert_eq!(
        navigate(&types, "user"),
        None,
        "names are not matched in any case"
    );
}

/// A blank SDL is neither a schema nor an error, and nothing is read from it.
#[test]
fn a_blank_sdl_reads_as_nothing() {
    for sdl in ["", "  \n\t ", "\u{feff}"] {
        assert_eq!(read(sdl), viewer::Outcome::default(), "{sdl:?}");
    }
}

/// A schema is read, and a failure is the error alone, so a schema never sits
/// beside it.
#[test]
fn an_sdl_is_a_schema_or_an_error() {
    let schema = read("type A { a: Int }");
    assert_eq!(schema.error, None);
    assert_eq!(schema.schema.unwrap().0.types.len(), 1);
    let error = read("type A {\n  a(: Int\n}");
    assert!(error.schema.is_none());
    assert!(error.error.unwrap().contains("line 2"));
}

/// The schema the example types in reads.
#[test]
fn the_example_schema_reads() {
    let schema = read(sample::SAMPLE_SCHEMA).schema.unwrap();
    assert_eq!(schema.0.types.len(), 10);
}

/// Two reads of one SDL are two schemas, and the page compares them by place.
#[test]
fn a_schema_is_compared_by_where_it_is() {
    let first = read("type A { a: Int }").schema.unwrap();
    let again = read("type A { a: Int }").schema.unwrap();
    assert_eq!(first, first.clone());
    assert_ne!(first, again);
}
