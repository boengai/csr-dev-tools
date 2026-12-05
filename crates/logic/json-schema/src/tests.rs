//! The cases of `main`'s `src/utils/json-schema.spec.ts` and of the Tool's
//! compute, with the same input and the same expected output.

use super::*;

mod bounds;
mod budget;
mod number;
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

#[test]
fn a_ref_into_the_schema_is_followed() {
    let schema = r##"{"definitions":{"x":{"type":"string"}},"properties":{"a":{"$ref":"#/definitions/x"}}}"##;
    assert_eq!(places(&violations(r#"{"a":1}"#, schema)), [("/a", "type")]);
}

#[test]
fn a_ref_to_another_document_is_refused() {
    for target in [
        "http://example.com/x.json",
        "https://example.com/x",
        "file:///etc/passwd",
        "other.json",
    ] {
        let schema = format!(r#"{{"$ref":"{target}"}}"#);
        assert_eq!(
            validate("1", &schema),
            Err("Invalid JSON Schema".to_owned()),
            "{target}"
        );
    }
}

/// The five drafts' meta-schemas are bundled, so a `$ref` to one needs no fetch.
#[test]
fn a_ref_to_a_meta_schema_needs_no_fetch() {
    let schema = r#"{"$ref":"http://json-schema.org/draft-07/schema#"}"#;
    assert!(matches!(
        validate(r#"{"type":"string"}"#, schema),
        Ok(Outcome::Valid(_))
    ));
    assert!(matches!(
        validate(r#"{"type":5}"#, schema),
        Ok(Outcome::Invalid(..))
    ));
}

/// `ajv` takes `contentMediaType` and `contentEncoding` as notes.
#[test]
fn content_keywords_are_notes() {
    for schema in [
        r#"{"contentEncoding":"base64"}"#,
        r#"{"contentMediaType":"application/json"}"#,
    ] {
        assert!(
            matches!(validate(r#""%%not{json""#, schema), Ok(Outcome::Valid(_))),
            "{schema}"
        );
    }
}

/// `main` knows no format, so it refuses every schema that has one; this
/// build checks the draft-07 formats it knows and leaves the rest.
#[test]
fn a_known_format_is_checked_and_an_unknown_one_is_not() {
    let found = violations(r#""nope""#, r#"{"format":"email"}"#);
    assert_eq!(places(&found), [("/", "format")]);
    assert_eq!(found[0].message, r#"must match format "email""#);
    assert!(matches!(
        validate(r#""a@b.co""#, r#"{"format":"email"}"#),
        Ok(Outcome::Valid(_))
    ));
    assert!(matches!(
        validate(r#""x""#, r#"{"format":"no-such"}"#),
        Ok(Outcome::Valid(_))
    ));
}

#[test]
fn a_keyword_it_does_not_know_is_ignored() {
    assert!(matches!(
        validate("1", r#"{"x-note":1,"type":"number"}"#),
        Ok(Outcome::Valid(_))
    ));
}

#[test]
fn a_pattern_with_look_ahead_is_matched() {
    assert!(matches!(
        validate(r#""abc""#, r#"{"pattern":"(?=a)abc"}"#),
        Ok(Outcome::Valid(_))
    ));
    assert!(matches!(
        validate(r#""xbc""#, r#"{"pattern":"(?=a)abc"}"#),
        Ok(Outcome::Invalid(..))
    ));
}

/// Characters count as code points, as `ajv` counts them.
#[test]
fn a_length_counts_code_points() {
    assert!(matches!(
        validate(r#""😀""#, r#"{"maxLength":1}"#),
        Ok(Outcome::Valid(_))
    ));
    assert!(matches!(
        validate(r#""😀😀""#, r#"{"maxLength":1}"#),
        Ok(Outcome::Invalid(..))
    ));
}

mod output {
    use super::*;

    #[test]
    fn check_writes_the_data_back_when_it_conforms() {
        assert_eq!(
            check("[1,2]", r#"{"type":"array"}"#),
            Ok("[\n  1,\n  2\n]".to_owned())
        );
    }

    #[test]
    fn check_counts_one_violation_in_the_singular() {
        assert_eq!(
            check(r#"{"name":"John","age":"x"}"#, SIMPLE),
            Err("1 validation error:\n/age — must be number (keyword: type)".to_owned())
        );
    }

    #[test]
    fn check_counts_several_in_the_plural() {
        assert_eq!(
            check(r#"{"name":1}"#, SIMPLE),
            Err("2 validation errors:\n/ — must have required property 'age' (keyword: required)\n/name — must be string (keyword: type)".to_owned())
        );
    }

    #[test]
    fn check_passes_a_refusal_on_as_it_is() {
        assert_eq!(
            check("{", "{}"),
            Err("Invalid JSON in data input".to_owned())
        );
    }

    #[test]
    fn a_list_past_the_cap_is_cut_and_says_so() {
        let data = format!("[{}]", vec![r#""x""#; MAX_VIOLATIONS + 5].join(","));
        let schema = r#"{"items":{"type":"integer"}}"#;
        let Ok(Outcome::Invalid(found, more)) = validate(&data, schema) else {
            panic!("not invalid")
        };
        assert_eq!((found.len(), more), (MAX_VIOLATIONS, true));
        let message = check(&data, schema).unwrap_err();
        assert!(
            message.starts_with("100+ validation errors:\n/0 — "),
            "{message}"
        );
        assert_eq!(message.lines().count(), MAX_VIOLATIONS + 1);
    }

    #[test]
    fn exactly_the_cap_is_not_cut() {
        let data = format!("[{}]", vec![r#""x""#; MAX_VIOLATIONS].join(","));
        let Ok(Outcome::Invalid(found, more)) = validate(&data, r#"{"items":{"type":"integer"}}"#)
        else {
            panic!("not invalid")
        };
        assert_eq!((found.len(), more), (MAX_VIOLATIONS, false));
    }

    #[test]
    fn a_result_too_long_to_show_is_a_message() {
        let data = format!(
            "{}{}{}",
            "[".repeat(100),
            vec!["1"; 300_000].join(","),
            "]".repeat(100)
        );
        let message = check(&data, "{}").unwrap_err();
        assert_eq!(message, "The validated JSON is over 4 MiB once indented");
    }
}
