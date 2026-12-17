//! What each keyword that fails says: `ajv`'s words, with the schema's own
//! limit and never the data.

use super::*;

/// The one violation of `data` against `schema`.
fn said(data: &str, schema: &str) -> (String, String) {
    let found = violations(data, schema);
    assert_eq!(found.len(), 1, "{found:?}");
    (found[0].keyword.clone(), found[0].message.clone())
}

fn says(data: &str, schema: &str, keyword: &str, message: &str) {
    assert_eq!(
        said(data, schema),
        (keyword.to_owned(), message.to_owned()),
        "{schema} {data}"
    );
}

#[test]
fn each_keyword_says_what_it_asks() {
    says("1", r#"{"type":"string"}"#, "type", "must be string");
    says(
        "1",
        r#"{"type":["string","null"]}"#,
        "type",
        "must be null,string",
    );
    says("1.5", r#"{"type":"integer"}"#, "type", "must be integer");
    says(
        "[]",
        r#"{"minItems":1}"#,
        "minItems",
        "must NOT have fewer than 1 items",
    );
    says(
        "[1,2]",
        r#"{"maxItems":1}"#,
        "maxItems",
        "must NOT have more than 1 items",
    );
    says(
        r#""a""#,
        r#"{"minLength":2}"#,
        "minLength",
        "must NOT have fewer than 2 characters",
    );
    says(
        r#""abc""#,
        r#"{"maxLength":2}"#,
        "maxLength",
        "must NOT have more than 2 characters",
    );
    says(
        "{}",
        r#"{"minProperties":1}"#,
        "minProperties",
        "must NOT have fewer than 1 properties",
    );
    says(
        r#"{"a":1,"b":2}"#,
        r#"{"maxProperties":1}"#,
        "maxProperties",
        "must NOT have more than 1 properties",
    );
}

#[test]
fn each_limit_says_its_number() {
    says("1", r#"{"minimum":2}"#, "minimum", "must be >= 2");
    says("3", r#"{"maximum":2.5}"#, "maximum", "must be <= 2.5");
    says(
        "2",
        r#"{"exclusiveMinimum":2}"#,
        "exclusiveMinimum",
        "must be > 2",
    );
    says(
        "2",
        r#"{"exclusiveMaximum":2}"#,
        "exclusiveMaximum",
        "must be < 2",
    );
    says(
        "3",
        r#"{"multipleOf":2}"#,
        "multipleOf",
        "must be multiple of 2",
    );
    says(
        r#""b""#,
        r#"{"pattern":"^a"}"#,
        "pattern",
        r#"must match pattern "^a""#,
    );
    says(
        r#""b""#,
        r#"{"format":"email"}"#,
        "format",
        r#"must match format "email""#,
    );
    says(
        "3",
        r#"{"enum":[1,2]}"#,
        "enum",
        "must be equal to one of the allowed values",
    );
    says("3", r#"{"const":1}"#, "const", "must be equal to constant");
}

#[test]
fn each_other_keyword_says_what_it_asks() {
    says(
        "[1,1]",
        r#"{"uniqueItems":true}"#,
        "uniqueItems",
        "must NOT have duplicate items",
    );
    says(
        "[1]",
        r#"{"contains":{"const":2}}"#,
        "contains",
        "must contain at least 1 valid item",
    );
    says(
        "1",
        r#"{"not":{"type":"number"}}"#,
        "not",
        "must NOT be valid",
    );
    says(
        r#"{"a":1}"#,
        r#"{"additionalProperties":false}"#,
        "additionalProperties",
        "must NOT have additional properties",
    );
    says(
        "[1,2]",
        r#"{"items":[{}],"additionalItems":false}"#,
        "additionalItems",
        "must NOT have more than 1 items",
    );
    says(
        r#"{"ab":1}"#,
        r#"{"propertyNames":{"maxLength":1}}"#,
        "propertyNames",
        "property name must be valid",
    );
    says(
        "{}",
        r#"{"required":["a"]}"#,
        "required",
        "must have required property 'a'",
    );
    says("1", "false", "falseSchema", "boolean schema is false");
}

#[test]
fn the_keywords_of_later_drafts_say_theirs() {
    let draft = |name: &str, body: &str| {
        format!(r#"{{"$schema":"https://json-schema.org/draft/{name}/schema",{body}}}"#)
    };
    says(
        "[1]",
        &draft("2019-09", r#""contains":{"const":2},"minContains":1"#),
        "minContains",
        "must contain at least 1 valid items",
    );
    says(
        "[1,1,1]",
        &draft("2020-12", r#""contains":{"const":1},"maxContains":2"#),
        "maxContains",
        "must contain no more than 2 valid items",
    );
    says(
        "[2]",
        &draft(
            "2020-12",
            r#""contains":{"const":1},"minContains":0,"items":{"const":1}"#,
        ),
        "const",
        "must be equal to constant",
    );
    says(
        "[1]",
        &draft("2020-12", r#""contains":{"const":1},"minContains":2"#),
        "minContains",
        "must contain at least 2 valid items",
    );
    says(
        r#"{"a":1,"b":2}"#,
        &draft(
            "2020-12",
            r#""properties":{"a":{}},"unevaluatedProperties":false"#,
        ),
        "unevaluatedProperties",
        "must NOT have unevaluated properties",
    );
    says(
        "[1,2]",
        &draft("2020-12", r#""prefixItems":[{}],"unevaluatedItems":false"#),
        "unevaluatedItems",
        "must NOT have unevaluated items",
    );
}

/// A name or a pattern the schema holds is quoted to 80 characters.
#[test]
fn a_long_name_or_pattern_is_cut() {
    let long = "p".repeat(200);
    let cut = format!("{}…", "p".repeat(80));
    says(
        "{}",
        &format!(r#"{{"required":["{long}"]}}"#),
        "required",
        &format!("must have required property '{cut}'"),
    );
    says(
        r#""x""#,
        &format!(r#"{{"pattern":"^{long}"}}"#),
        "pattern",
        &format!("must match pattern \"^{}…\"", "p".repeat(79)),
    );
    let exact = "p".repeat(80);
    says(
        "{}",
        &format!(r#"{{"required":["{exact}"]}}"#),
        "required",
        &format!("must have required property '{exact}'"),
    );
}

/// The data is never quoted, however long.
#[test]
fn a_message_never_holds_the_data() {
    let data = format!(r#""{}""#, "secret".repeat(1000));
    let (_, message) = said(&data, r#"{"type":"number"}"#);
    assert_eq!(message, "must be number");
    let (_, message) = said(&data, r#"{"enum":["a"]}"#);
    assert!(!message.contains("secret"));
}

#[test]
fn a_pattern_that_costs_too_much_to_match_says_so() {
    let found = violations(
        &format!(r#""{}!""#, "a".repeat(400)),
        r#"{"pattern":"^(a*)*\\1$"}"#,
    );
    assert_eq!(places(&found), [("/", "pattern")]);
    assert_eq!(
        found[0].message,
        "pattern is too costly to match against this value"
    );
}
