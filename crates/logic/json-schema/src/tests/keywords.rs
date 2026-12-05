//! Refs, formats, patterns and the keywords this build reads as notes.

use super::*;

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
