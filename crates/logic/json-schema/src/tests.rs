//! The cases of `main`'s `src/utils/json-schema.spec.ts` and of the Tool's
//! compute, with the same input and the same expected output.

use super::*;

mod bounds;
mod budget;
mod estimate;
mod keywords;
mod number;
mod output;
mod recursion;
mod stringify;
mod wording;

const SIMPLE: &str = r#"{"type":"object","required":["name","age"],"properties":{"name":{"type":"string"},"age":{"type":"number"}}}"#;

/// The violations of data that does not conform.
fn violations(data: &str, schema: &str) -> Vec<Violation> {
    match validate(data, schema) {
        Ok(Outcome::Invalid(found, _)) => found,
        other => panic!("expected violations: {other:?}"),
    }
}

fn places(found: &[Violation]) -> Vec<(&str, &str)> {
    found
        .iter()
        .map(|violation| (violation.path.as_str(), violation.keyword.as_str()))
        .collect()
}

#[test]
fn matching_data_is_valid_and_written_back_indented() {
    assert_eq!(
        validate(r#"{"name":"John","age":30}"#, SIMPLE),
        Ok(Outcome::Valid(
            "{\n  \"name\": \"John\",\n  \"age\": 30\n}".to_owned()
        ))
    );
}

#[test]
fn a_wrong_type_is_named_with_its_path_and_keyword() {
    let found = violations(r#"{"name":"John","age":"thirty"}"#, SIMPLE);
    assert_eq!(places(&found), [("/age", "type")]);
    assert_eq!(found[0].message, "must be number");
}

#[test]
fn a_missing_property_is_a_required_violation_at_the_object() {
    let found = violations(r#"{"name":"John"}"#, SIMPLE);
    assert_eq!(places(&found), [("/", "required")]);
    assert_eq!(found[0].message, "must have required property 'age'");
}

#[test]
fn array_items_are_checked_one_by_one() {
    let found = violations(
        r#"[1,"two",3]"#,
        r#"{"type":"array","items":{"type":"number"}}"#,
    );
    assert_eq!(places(&found), [("/1", "type")]);
}

#[test]
fn nested_objects_have_deep_paths() {
    let schema = r#"{"type":"object","properties":{"address":{"type":"object","properties":{"zip":{"type":"string"}}}}}"#;
    let found = violations(r#"{"address":{"zip":12345}}"#, schema);
    assert_eq!(places(&found), [("/address/zip", "type")]);
}

#[test]
fn a_path_escapes_a_slash_and_a_tilde_as_a_json_pointer_does() {
    let schema = r#"{"properties":{"a/b":{"type":"string"},"a~b":{"type":"string"}}}"#;
    let found = violations(r#"{"a/b":1,"a~b":2}"#, schema);
    let mut paths: Vec<&str> = found
        .iter()
        .map(|violation| violation.path.as_str())
        .collect();
    paths.sort_unstable();
    assert_eq!(paths, ["/a~0b", "/a~1b"]);
}

#[test]
fn every_violation_is_listed() {
    let found = violations(r#"{"name":123}"#, SIMPLE);
    assert_eq!(places(&found), [("/", "required"), ("/name", "type")]);
}

#[test]
fn data_that_is_not_json_is_named() {
    assert_eq!(
        validate("{bad json", SIMPLE),
        Err("Invalid JSON in data input".to_owned())
    );
    assert_eq!(
        validate("", SIMPLE),
        Err("Invalid JSON in data input".to_owned())
    );
}

#[test]
fn a_schema_that_is_not_json_is_named() {
    assert_eq!(
        validate("{}", "{bad schema"),
        Err("Invalid JSON in schema input".to_owned())
    );
    assert_eq!(
        validate("{}", ""),
        Err("Invalid JSON in schema input".to_owned())
    );
}

/// `main` reads the data first, so bad data hides a bad schema.
#[test]
fn the_data_is_read_before_the_schema() {
    assert_eq!(
        validate("{", "{"),
        Err("Invalid JSON in data input".to_owned())
    );
}

#[test]
fn a_schema_that_parses_but_is_not_one_is_named() {
    for schema in [
        r#"{"type":999}"#,
        r#"{"minimum":"a"}"#,
        "5",
        "null",
        "[]",
        r#"{"pattern":"["}"#,
    ] {
        assert_eq!(
            validate("{}", schema),
            Err("Invalid JSON Schema".to_owned()),
            "{schema}"
        );
    }
}

#[test]
fn a_schema_is_draft_07_unless_it_says_another() {
    // Draft-07 reads `items` as a tuple, 2020-12 as a schema for every item.
    let tuple = r#"{"items":[{"type":"number"}]}"#;
    assert!(matches!(
        validate(r#"[1,"x"]"#, tuple),
        Ok(Outcome::Valid(_))
    ));
    let later = r#"{"$schema":"https://json-schema.org/draft/2020-12/schema","prefixItems":[{"type":"number"}],"items":false}"#;
    assert!(matches!(validate("[1]", later), Ok(Outcome::Valid(_))));
    assert!(matches!(validate("[1,2]", later), Ok(Outcome::Invalid(..))));
    let old = r#"{"$schema":"http://json-schema.org/draft-04/schema#","minimum":1,"exclusiveMinimum":true}"#;
    assert!(matches!(validate("1", old), Ok(Outcome::Invalid(..))));
    assert!(matches!(validate("2", old), Ok(Outcome::Valid(_))));
}

#[test]
fn a_schema_of_a_draft_nobody_knows_is_not_a_schema() {
    for schema in [
        r#"{"$schema":"http://example.com/mine","type":"number"}"#,
        r#"{"$schema":5}"#,
    ] {
        assert_eq!(
            validate("1", schema),
            Err("Invalid JSON Schema".to_owned()),
            "{schema}"
        );
    }
}

#[test]
fn a_boolean_schema_is_a_schema() {
    assert!(matches!(validate("1", "true"), Ok(Outcome::Valid(_))));
    let found = violations("1", "false");
    assert_eq!(places(&found), [("/", "falseSchema")]);
}

/// `ajv` lists what each branch of an `anyOf` said, then the `anyOf`.
#[test]
fn the_branches_of_a_failed_any_of_are_listed_before_it() {
    let found = violations("5", r#"{"anyOf":[{"type":"string"},{"minimum":30}]}"#);
    assert_eq!(
        places(&found),
        [("/", "type"), ("/", "minimum"), ("/", "anyOf")]
    );
    let found = violations("5", r#"{"oneOf":[{"type":"string"},{"maximum":1}]}"#);
    assert_eq!(
        places(&found),
        [("/", "type"), ("/", "maximum"), ("/", "oneOf")]
    );
}

/// A value that matches two branches of `oneOf` has no branch to name.
#[test]
fn a_one_of_that_two_branches_meet_is_one_violation() {
    let found = violations("5", r#"{"oneOf":[{"type":"number"},{"minimum":3}]}"#);
    assert_eq!(places(&found), [("/", "oneOf")]);
}
