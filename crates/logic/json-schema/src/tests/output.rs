//! The Tool's compute, and what it says of a list of violations.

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
