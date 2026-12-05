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

/// `JSON.parse` reads `9007199254740993` as `9007199254740992`, so the data is
/// checked as `main` checks it and written as it was checked: the text that
/// comes back passes the schema that passed it.
#[test]
fn an_integer_past_a_double_is_checked_as_it_is_written() {
    let schema = r#"{"properties":{"id":{"const":9007199254740993}}}"#;
    let Ok(Outcome::Valid(text)) = validate(r#"{"id":9007199254740993}"#, schema) else {
        panic!("not valid")
    };
    assert_eq!(text, "{\n  \"id\": 9007199254740992\n}");
    assert!(matches!(validate(&text, schema), Ok(Outcome::Valid(_))));
    // The schema's number is read as a double too, so the neighbour is the same.
    assert!(matches!(
        validate(r#"{"id":9007199254740992}"#, schema),
        Ok(Outcome::Valid(_))
    ));
    assert!(matches!(
        validate(
            r#"{"id":-9007199254740993}"#,
            r#"{"minimum":-9007199254740992}"#
        ),
        Ok(Outcome::Valid(_))
    ));
}

/// Two integers that round to the same double are the same number, whichever
/// of them spells that double with the fewer digits.
#[test]
fn integers_that_round_to_one_double_are_equal() {
    // 1e18 is exact; the doubles near it are 128 apart, so 100 rounds up to 128.
    let schema = r#"{"const":1000000000000000128}"#;
    assert!(matches!(
        validate("1000000000000000100", schema),
        Ok(Outcome::Valid(_))
    ));
    assert!(matches!(
        validate("1000000000000000128", r#"{"const":1000000000000000100}"#),
        Ok(Outcome::Valid(_))
    ));
}

/// The same holds for an integer in a list, however deep: it passes the schema
/// that its neighbour double passes.
#[test]
fn an_integer_in_a_list_is_checked_as_it_is_written() {
    let schema = r#"{"properties":{"ids":{"items":{"items":{"const":9007199254740992}}}}}"#;
    assert!(matches!(
        validate(r#"{"ids":[[9007199254740993]]}"#, schema),
        Ok(Outcome::Valid(_))
    ));
}

/// A request too large to list asks the engine for no error that holds the
/// errors of every branch: the verdict is all it says.
#[test]
fn a_large_request_of_branches_says_only_that_it_is_invalid() {
    for keyword in ["anyOf", "oneOf"] {
        let branches = vec![r#"{"type":"integer"}"#; 40].join(",");
        let schema = format!(r#"{{"items":{{"{keyword}":[{branches}]}}}}"#);
        let failing = format!("[{}]", vec![r#""x""#; 5_000].join(","));
        let Ok(Outcome::Invalid(found, more)) = validate(&failing, &schema) else {
            panic!("{keyword}: not invalid")
        };
        assert_eq!((found.len(), more), (1, true), "{keyword}");
        assert_eq!(found[0].keyword, "schema", "{keyword}");
        if keyword == "anyOf" {
            let conforming = format!("[{}]", vec!["1"; 5_000].join(","));
            assert!(matches!(
                validate(&conforming, &schema),
                Ok(Outcome::Valid(_))
            ));
        }
    }
}
