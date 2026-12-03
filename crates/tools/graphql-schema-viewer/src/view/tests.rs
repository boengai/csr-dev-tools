//! What `main`'s `GraphqlSchemaViewer.tsx` draws that the state decides.

use super::*;

mod page;

use page::{Args, render};

/// `main`'s `COMPREHENSIVE_SDL`, shorter.
const SDL: &str = r#"
"""A user in the system"""
type User implements Node {
  id: ID!
  role(from: Int = 10, tags: [String!] = ["a"]): Role!
  posts: [Post!]! @deprecated(reason: "Use feed")
  "Who wrote it"
  email: String
}
type Post implements Node { id: ID! }
interface Node { id: ID! }
union SearchResult = User | Post
enum Role {
  ADMIN
  "Be careful"
  USER @deprecated(reason: "Use ADMIN")
}
input CreateUserInput { name: String!, role: Role = USER }
scalar DateTime
"#;

mod empty {
    use super::*;

    #[test]
    fn the_empty_tool_offers_the_editor_and_the_example() {
        let page = render(Args::default());
        assert_eq!(page.attrs("data-testid"), ["code-input-graphql-sdl-input"]);
        assert!(page.says("Paste a GraphQL schema to explore its types and fields"));
        assert!(page.says("Load Example Schema"));
        assert!(!page.names("Filter types"));
    }

    #[test]
    fn the_editor_is_named_by_a_label_that_is_not_drawn() {
        let page = render(Args::default());
        assert!(page.says("GraphQL SDL input"));
        assert!(
            page.attrs("class")
                .iter()
                .any(|class| class.contains("[&_label]:sr-only"))
        );
        assert_eq!(
            page.attrs("placeholder"),
            [] as [&str; 0],
            "the editor holds its own placeholder"
        );
    }
}

mod error {
    use super::*;

    #[test]
    fn an_error_is_the_status_and_nothing_else_is_shown() {
        let page = render(Args::reading("type A {\n  a(: Int\n}"));
        assert!(page.attrs("role").contains(&"alert"));
        assert!(
            page.texts
                .iter()
                .any(|text| text.starts_with("Syntax error at line 2"))
        );
        assert!(
            !page.says("Load Example Schema"),
            "an error is not the empty state"
        );
        assert!(!page.names("Filter types"));
    }

    #[test]
    fn a_fault_of_the_editor_is_the_status_too() {
        let page = render(Args {
            fault: Some("no browser to load a bridge in".to_owned()),
            ..Args::default()
        });
        assert!(page.says("no browser to load a bridge in"));
        assert!(!page.says("Load Example Schema"));
    }
}

mod list {
    use super::*;

    #[test]
    fn every_type_is_listed_with_its_kind() {
        let page = render(Args::reading(SDL));
        for label in [
            "User - Object type",
            "Node - Interface type",
            "SearchResult - Union type",
            "Role - Enum type",
            "CreateUserInput - Input Object type",
            "DateTime - Scalar type",
        ] {
            assert!(page.names(label), "{label}");
        }
    }

    #[test]
    fn the_filter_is_a_field_named_for_assistive_technology() {
        let page = render(Args::reading(SDL));
        assert!(page.names("Filter types"));
        assert_eq!(page.attrs("placeholder"), ["Filter types..."]);
        assert_eq!(page.attrs("name"), ["graphql-type-filter"]);
    }

    #[test]
    fn no_type_picked_asks_for_one() {
        let page = render(Args::reading(SDL));
        assert!(page.says("Select a type from the list to view details"));
    }

    #[test]
    fn a_type_that_is_gone_is_no_pick() {
        let page = render(Args::reading(SDL).selecting("Gone"));
        assert!(page.says("Select a type from the list to view details"));
        assert!(!page.attrs("aria-current").contains(&"true"));
    }

    #[test]
    fn the_filter_leaves_the_types_that_match_and_says_when_none_do() {
        let page = render(Args::reading(SDL).filtering("datetime"));
        assert!(page.names("DateTime - Scalar type"));
        assert!(!page.names("User - Object type"));
        let none = render(Args::reading(SDL).filtering("zzz"));
        assert!(none.says("No types match filter"));
    }

    /// The filter narrows the list, not the pick.
    #[test]
    fn the_pick_stays_when_the_filter_hides_it() {
        let page = render(Args::reading(SDL).selecting("User").filtering("datetime"));
        assert!(page.says("A user in the system"));
        assert!(!page.names("User - Object type"));
    }

    #[test]
    fn the_picked_type_is_the_current_one() {
        let page = render(Args::reading(SDL).selecting("Role"));
        assert_eq!(page.attrs("aria-current"), ["true"]);
        assert_eq!(
            page.attrs("data-state")
                .iter()
                .filter(|state| **state == "active")
                .count(),
            1
        );
    }
}

mod detail {
    use super::*;

    fn user() -> page::Page {
        render(Args::reading(SDL).selecting("User"))
    }

    #[test]
    fn the_header_has_the_name_the_kind_and_the_description() {
        let page = user();
        assert!(page.tags.contains(&"h3"));
        assert!(page.says("User"));
        assert!(page.says("Object"));
        assert!(page.says("A user in the system"));
        assert!(page.names("Object type"));
    }

    #[test]
    fn the_interfaces_lead_to_their_types() {
        let page = user();
        assert!(page.says("Implements:"));
        assert!(page.names("Navigate to type Node"));
    }

    #[test]
    fn a_field_has_its_arguments_its_type_and_its_notes() {
        let page = user();
        assert!(page.says("Fields"));
        assert!(page.says("role"));
        assert!(page.says("from: "));
        assert!(page.says(" = 10"));
        assert!(page.says(r#" = ["a"]"#));
        assert!(page.names("Navigate to type Int"));
        assert!(page.names("Navigate to type [String!]"));
        assert!(page.names("Navigate to type Role!"));
        assert!(page.names("Navigate to type [Post!]!"));
        assert!(page.says("Who wrote it"));
    }

    #[test]
    fn a_deprecated_field_says_so_and_why() {
        let page = user();
        assert!(page.says("Deprecated"));
        assert!(page.says("Deprecated: Use feed"));
        assert_eq!(
            page.texts
                .iter()
                .filter(|text| *text == "Deprecated")
                .count(),
            1
        );
    }

    #[test]
    fn an_enum_lists_its_values() {
        let page = render(Args::reading(SDL).selecting("Role"));
        assert!(page.says("Values"));
        assert!(page.says("ADMIN"));
        assert!(page.says("Be careful"));
        assert!(page.says("Deprecated: Use ADMIN"));
        assert!(!page.says("Fields"));
    }

    #[test]
    fn a_union_lists_its_members() {
        let page = render(Args::reading(SDL).selecting("SearchResult"));
        assert!(page.says("Possible Types"));
        assert!(page.names("Navigate to type User"));
        assert!(page.names("Navigate to type Post"));
    }

    #[test]
    fn an_input_lists_its_fields_with_no_arguments() {
        let page = render(Args::reading(SDL).selecting("CreateUserInput"));
        assert!(page.says("Input Fields"));
        assert!(page.says("name"));
        assert!(page.names("Navigate to type String!"));
        assert!(
            !page.says(" = USER"),
            "the viewer does not show an input field's default"
        );
        assert!(!page.says("Fields"));
    }

    #[test]
    fn a_scalar_has_a_header_and_nothing_under_it() {
        let page = render(Args::reading(SDL).selecting("DateTime"));
        assert!(page.says("DateTime"));
        for heading in [
            "Fields",
            "Input Fields",
            "Values",
            "Possible Types",
            "Implements:",
        ] {
            assert!(!page.says(heading), "{heading}");
        }
    }

    /// What the SDL says is text: a tag in it is a text node, not an element.
    #[test]
    fn a_description_is_text_and_never_markup() {
        let evil =
            "<img src=x onerror=alert(1)><script>alert(2)</script> **bold** [x](javascript:1)";
        let sdl = format!(
            "\"\"\"{evil}\"\"\" type A {{ a(x: String = \"<b>\"): Int @deprecated(reason: \"<i>no</i>\") }}"
        );
        let page = render(Args::reading(&sdl).selecting("A"));
        assert!(page.says(evil));
        assert!(page.says("Deprecated: <i>no</i>"));
        assert!(page.says(r#" = "<b>""#));
        for tag in ["img", "script", "b", "i", "a"] {
            assert!(!page.tags.contains(&tag), "{tag}");
        }
    }

    /// `main` shows a description or a reason only when it is not empty.
    #[test]
    fn an_empty_description_and_an_empty_reason_are_not_shown() {
        let sdl = r#""" """ type A { "" a: Int @deprecated(reason: "") b: Int } enum E { "" X @deprecated(reason: "") }"#;
        let page = render(Args::reading(sdl).selecting("A"));
        assert!(!page.says("Deprecated"));
        assert!(!page.texts.iter().any(|text| text.starts_with("Deprecated")));
        let page = render(Args::reading(sdl).selecting("E"));
        assert!(!page.says("Deprecated"));
    }
}
