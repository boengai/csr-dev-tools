//! The syntax a parts of which `apollo-parser` leaves out without an error:
//! each part missing alone, and every part there.

use crate::syntax::missing_part;

fn missing(sdl: &str) -> bool {
    missing_part(sdl).is_some()
}

#[test]
fn an_argument_needs_its_colon_and_its_value() {
    for sdl in [
        "type A { a: Int @d(x: 1) } directive @d(x: Int) on FIELD_DEFINITION",
        "type A { a: Int @d(x: 1, y: [1]) } directive @d(x: Int, y: [Int]) on FIELD_DEFINITION",
    ] {
        assert!(!missing(sdl), "{sdl}");
    }
    for sdl in [
        "type A { a: Int @d(x) }",
        "type A { a: Int @d(x:) }",
        "type A { a: Int @d(x y: 1) }",
    ] {
        assert!(missing(sdl), "{sdl}");
    }
}

#[test]
fn an_object_field_needs_its_colon_and_its_value() {
    assert!(!missing("type A { a(x: In = {a: 1, b: {c: 2}}): Int }"));
    for sdl in [
        "type A { a(x: In = {a}): Int }",
        "type A { a(x: In = {a:}): Int }",
        "type A { a(x: In = {a a: 1}): Int }",
    ] {
        assert!(missing(sdl), "{sdl}");
    }
}

#[test]
fn a_root_operation_needs_its_colon_and_its_type() {
    assert!(!missing("schema { query: Q mutation: M }"));
    for sdl in [
        "schema { query }",
        "schema { query: }",
        "schema { query Q }",
    ] {
        assert!(missing(sdl), "{sdl}");
    }
}

#[test]
fn a_schema_definition_needs_its_braces_and_an_extension_does_not() {
    assert!(!missing("schema { query: Q }"));
    assert!(!missing("extend schema @d"));
    assert!(missing("schema @d"));
    assert!(missing("schema"));
}

#[test]
fn a_schema_extension_with_empty_braces_is_refused() {
    assert!(!missing("extend schema { query: Q }"));
    for sdl in [
        "extend schema @d {}",
        "extend schema {}",
        "extend schema @d { }",
    ] {
        assert!(missing(sdl), "{sdl}");
    }
    let sdl = "extend schema @d { # none\n }";
    let at = missing_part(sdl).map(|problem| problem.offset);
    assert_eq!(at, sdl.rfind('}'));
}

/// A schema extension is the parent of the arguments in its directives, so the
/// first part missing in the text is not the first one the tree shows.
#[test]
fn the_first_missing_part_in_the_text_is_the_one_reported() {
    let sdl = "extend schema @d(x)\n{}";
    let at = missing_part(sdl).map(|problem| problem.offset);
    assert_eq!(at, sdl.find(')'));
}

/// It is placed at the token after the part that is missing, which is where
/// `graphql-js` blames.
#[test]
fn a_missing_part_is_placed_at_the_next_token() {
    let sdl = "type A { a: Int @d(x ,\n  # a note\n y: 1) }";
    let at = missing_part(sdl).map(|problem| problem.offset);
    assert_eq!(at, sdl.find("y:"));
    let at = missing_part("schema { query: }").map(|problem| problem.offset);
    assert_eq!(at, Some(16));
}
