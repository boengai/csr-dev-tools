//! What untrusted input may ask of the page: each bound is a message, never a
//! panic or a hang.

use super::*;
use crate::budget::Limits;

fn nested(depth: usize, leaf: &str, open: &str, close: &str) -> String {
    format!("{}{leaf}{}", open.repeat(depth), close.repeat(depth))
}

#[test]
fn a_document_may_nest_127_levels_and_not_128() {
    assert!(matches!(
        validate(&nested(MAX_DEPTH, "1", "[", "]"), "{}"),
        Ok(Outcome::Valid(_))
    ));
    assert_eq!(
        validate(&nested(MAX_DEPTH + 1, "1", "[", "]"), "{}"),
        Err("The JSON data nests more than 127 levels deep".to_owned())
    );
    assert_eq!(
        validate("{}", &nested(MAX_DEPTH + 1, "{}", r#"{"not":"#, "}")),
        Err("The JSON schema nests more than 127 levels deep".to_owned())
    );
    assert_eq!(
        validate(&nested(MAX_DEPTH + 1, "1", r#"{"a":"#, "}"), "{}"),
        Err("The JSON data nests more than 127 levels deep".to_owned())
    );
}

#[test]
fn the_deepest_schema_and_data_are_checked_without_overflowing_the_stack() {
    for keyword in ["not", "items"] {
        let schema = nested(
            60,
            r#"{"type":"string"}"#,
            &format!(r#"{{"{keyword}":"#),
            "}",
        );
        let data = nested(60, "1", "[", "]");
        assert!(validate(&data, &schema).is_ok(), "{keyword}");
    }
    let tree = r##"{"definitions":{"n":{"properties":{"a":{"$ref":"#/definitions/n"}}}},"$ref":"#/definitions/n"}"##;
    assert!(validate(&nested(120, "1", r#"{"a":"#, "}"), tree).is_ok());
}

/// WebAssembly's stack is 1 MiB. The deepest schema and data the bounds let
/// through are answered on one that size, in a debug build, whose frames are
/// the larger.
#[test]
fn the_deepest_request_is_answered_on_a_one_mebibyte_stack() {
    let answered = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(|| {
            let data = nested(MAX_DEPTH, "1", "[", "]");
            for keyword in ["not", "items", "contains", "additionalItems"] {
                let schema = nested(
                    MAX_DEPTH - 1,
                    r#"{"type":"number"}"#,
                    &format!(r#"{{"{keyword}":"#),
                    "}",
                );
                assert!(validate(&data, &schema).is_ok(), "{keyword}");
            }
            let tree = r##"{"definitions":{"n":{"properties":{"a":{"$ref":"#/definitions/n"}}}},"$ref":"#/definitions/n"}"##;
            let data = nested(MAX_DEPTH - 1, "1", r#"{"a":"#, "}");
            assert!(validate(&data, tree).is_ok());
        })
        .unwrap()
        .join();
    assert!(answered.is_ok(), "the stack overflowed or a check failed");
}

#[test]
fn a_document_is_read_up_to_two_mebibytes_and_not_past_them() {
    let fits = format!(r#""{}""#, "x".repeat(MAX_INPUT_BYTES - 2));
    assert!(matches!(validate(&fits, "{}"), Ok(Outcome::Valid(_))));
    let past = format!(r#""{}""#, "x".repeat(MAX_INPUT_BYTES - 1));
    assert_eq!(
        validate(&past, "{}"),
        Err("The JSON data is over 2 MiB, too large to validate here".to_owned())
    );
    let schema = format!(r#"{{"title":"{}"}}"#, "x".repeat(MAX_INPUT_BYTES));
    assert_eq!(
        validate("1", &schema),
        Err("The JSON schema is over 2 MiB, too large to validate here".to_owned())
    );
}

#[test]
fn a_hostile_pattern_cannot_hang_the_match() {
    let item = format!("{}!", "a".repeat(5_000));
    for pattern in ["^(a+)+$", "^(a|aa)+$", "^(a*)*$", "(a+)+b"] {
        let data = format!("[{}]", vec![format!("\"{item}\""); 20].join(","));
        let schema = format!(r#"{{"items":{{"pattern":"{pattern}"}}}}"#);
        assert!(validate(&data, &schema).is_ok(), "{pattern}");
    }
}

#[test]
fn a_pattern_too_big_to_compile_is_not_a_schema() {
    for pattern in [
        "a{1000}{1000}{1000}",
        "(a{1000}){1000}",
        r"\\p{L}{1000}{1000}",
    ] {
        let schema = format!(r#"{{"pattern":"{pattern}"}}"#);
        assert_eq!(
            validate(r#""a""#, &schema),
            Err("Invalid JSON Schema".to_owned()),
            "{pattern}"
        );
    }
    let huge = format!(r#"{{"pattern":"{}"}}"#, "a".repeat(1_500_000));
    assert_eq!(
        validate(r#""a""#, &huge),
        Err("Invalid JSON Schema".to_owned())
    );
}

#[test]
fn a_ref_that_loops_is_checked_without_looping() {
    for schema in [
        r##"{"$ref":"#"}"##,
        r##"{"allOf":[{"$ref":"#"}]}"##,
        r##"{"not":{"$ref":"#"}}"##,
        r##"{"definitions":{"a":{"$ref":"#/definitions/b"},"b":{"$ref":"#/definitions/a"}},"$ref":"#/definitions/a"}"##,
        r##"{"definitions":{"a":{"oneOf":[{"$ref":"#/definitions/a"},{"type":"string"}]}},"$ref":"#/definitions/a"}"##,
        r##"{"properties":{"a":{"$ref":"#"}}}"##,
    ] {
        assert!(validate(r#"{"a":{"a":1}}"#, schema).is_ok(), "{schema}");
    }
}

/// Past [`MAX_LISTED_WORK`] only the first violation is built, so a request of
/// a million violations costs one.
#[test]
fn a_large_request_lists_its_first_violation_only() {
    let items = 5_000;
    let data = format!("[{}]", vec![r#""x""#; items].join(","));
    let allof = vec![r#"{"type":"integer"}"#; 40].join(",");
    let schema = format!(r#"{{"items":{{"allOf":[{allof}]}}}}"#);
    let Ok(Outcome::Invalid(found, more)) = validate(&data, &schema) else {
        panic!("not invalid")
    };
    assert_eq!((found.len(), more), (1, true));
    assert_eq!(
        check(&data, &schema).unwrap_err().lines().next(),
        Some("1+ validation errors:")
    );
}

#[test]
fn a_large_request_that_conforms_is_valid() {
    let data = format!("[{}]", vec!["1"; 5_000].join(","));
    let allof = vec![r#"{"type":"integer"}"#; 40].join(",");
    let schema = format!(r#"{{"items":{{"allOf":[{allof}]}}}}"#);
    assert!(matches!(validate(&data, &schema), Ok(Outcome::Valid(_))));
}

/// What a request past the work says, which is what it says whatever the
/// limits are. The limits are small here, so the request is too.
#[test]
fn a_request_past_the_work_it_does_is_refused() {
    let limits = Limits {
        listed: 10,
        most: 100,
    };
    let data = format!("[{}]", vec!["1"; 40].join(","));
    let Err(message) = validate_within(&data, r#"{"items":{"type":"integer"}}"#, limits) else {
        panic!("ran")
    };
    assert_eq!(
        message,
        "This schema and data ask for more checking than this page does: shorten the data, or the schema's $refs"
    );
    assert!(validate_within("[1]", r#"{"items":{"type":"integer"}}"#, limits).is_ok());
}

/// Past the listed work only the first violation is built, and a request that
/// conforms is valid either way.
#[test]
fn a_request_past_the_listed_work_is_checked_for_its_first_violation() {
    let limits = Limits {
        listed: 10,
        most: 1_000,
    };
    let schema = r#"{"items":{"type":"integer"}}"#;
    let Ok(Outcome::Invalid(found, more)) =
        validate_within(r#"["a","b","c","d","e"]"#, schema, limits)
    else {
        panic!("not invalid")
    };
    assert_eq!((places(&found), more), (vec![("/0", "type")], true));
    assert!(matches!(
        validate_within("[1,2,3,4,5]", schema, limits),
        Ok(Outcome::Valid(_))
    ));
}

#[test]
fn many_items_that_all_fail_are_listed_to_the_cap_and_no_further() {
    let data = format!("[{}]", vec![r#""x""#; 50_000].join(","));
    let Ok(Outcome::Invalid(found, more)) = validate(&data, r#"{"items":{"type":"integer"}}"#)
    else {
        panic!("not invalid")
    };
    assert_eq!((found.len(), more), (MAX_VIOLATIONS, true));
}

#[test]
fn a_hostile_format_is_a_violation_and_not_a_hang() {
    for (format, data) in [
        ("regex", "a{1000}{1000}{1000}".to_owned()),
        ("ipv6", ":".repeat(100_000)),
        ("email", format!("{}@x.com", "a".repeat(100_000))),
        ("hostname", "a.".repeat(50_000)),
        ("uri", format!("http://{}", "a".repeat(100_000))),
        (
            "date-time",
            format!("2024-01-01T00:00:00.{}Z", "0".repeat(100_000)),
        ),
    ] {
        assert!(
            validate(
                &format!("\"{data}\""),
                &format!(r#"{{"format":"{format}"}}"#)
            )
            .is_ok(),
            "{format}"
        );
    }
}

#[test]
fn a_wide_unique_items_check_is_not_quadratic() {
    let items: Vec<String> = (0..20_000)
        .map(|n| format!(r#"{{"a":[{n},{{"b":{n}}}]}}"#))
        .collect();
    let data = format!("[{}]", items.join(","));
    assert!(matches!(
        validate(&data, r#"{"uniqueItems":true}"#),
        Ok(Outcome::Valid(_))
    ));
}

/// A property name may be as long as the document, and the message holds the
/// path of every violation.
#[test]
fn a_long_property_name_is_cut_in_a_path() {
    let name = "k".repeat(100_000);
    let data = format!(r#"{{"{name}":1}}"#);
    let Ok(Outcome::Invalid(found, _)) =
        validate(&data, r#"{"additionalProperties":{"type":"string"}}"#)
    else {
        panic!("not invalid")
    };
    assert_eq!(found[0].path.chars().count(), 201); // 200 of the path and "…"
    assert!(found[0].path.ends_with('…'));
    assert!(
        check(&data, r#"{"additionalProperties":{"type":"string"}}"#)
            .unwrap_err()
            .len()
            < 1_000
    );
}
