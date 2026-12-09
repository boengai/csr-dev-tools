//! What `main`'s `JsonSchemaValidator.tsx` and its DOM spec expect of the
//! Tool: the fields it saves, the words it says, and the samples it shows.

use logic_json_schema::check;

use super::*;

mod worker_cases;

#[test]
fn the_tool_saves_its_data_and_its_schema_under_main_s_names() {
    let fields = Fields::of("{}", r#"{"type":"object"}"#);
    assert_eq!(
        serde_json::to_string(&fields).unwrap(),
        r#"{"schema":"{\"type\":\"object\"}","source":"{}"}"#
    );
    assert_eq!(
        fields.restored(),
        ("{}".to_owned(), Some(r#"{"type":"object"}"#.to_owned()))
    );
}

/// A schema saved without data, and data without a schema, are each restored
/// as they were, the other field empty (`persist` lays a stored value over the
/// default before it reads it).
#[test]
fn a_value_with_one_field_restores_the_other_empty() {
    let only_schema = Fields::of("", "{}");
    assert_eq!(
        only_schema.restored(),
        (String::new(), Some("{}".to_owned()))
    );
    let only_data = Fields::of("[]", "");
    assert_eq!(only_data.restored(), ("[]".to_owned(), Some(String::new())));
    assert_eq!(
        Fields::default().restored(),
        (String::new(), Some(String::new()))
    );
}

/// `main`'s DOM spec finds the notice by its first word.
#[test]
fn a_valid_result_says_so() {
    assert_eq!(VALID, "Valid — the JSON conforms to the schema");
}

/// The samples `main` shows are JSON that conforms to nothing in particular
/// but parses, so a user who clears the editor sees what to type.
#[test]
fn the_placeholders_are_json() {
    for sample in [DATA_PLACEHOLDER, SCHEMA_PLACEHOLDER] {
        assert!(
            serde_json::from_str::<serde_json::Value>(sample).is_ok(),
            "{sample}"
        );
    }
}

/// The two samples validate each other, so the placeholder pair is a working
/// example.
#[test]
fn the_sample_data_conforms_to_the_sample_schema() {
    assert!(check(DATA_PLACEHOLDER, SCHEMA_PLACEHOLDER).is_ok());
}

/// The status slot gets the logic's message as it is: the count, then a line
/// for each violation.
#[test]
fn a_violation_is_listed_for_the_status_slot() {
    let message = check(r#"{"name": 1}"#, SCHEMA_PLACEHOLDER).unwrap_err();
    assert_eq!(
        message,
        "1 validation error:\n/name — must be string (keyword: type)"
    );
}
