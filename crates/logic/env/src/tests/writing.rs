//! Writing a JSON object as `.env` text.

use super::*;

#[test]
fn an_object_of_plain_values_is_key_equals_value() {
    assert_eq!(
        json_to_env(r#"{"FOO":"bar","BAZ":"123"}"#).unwrap(),
        "FOO=bar\nBAZ=123"
    );
}

#[test]
fn a_number_a_boolean_and_a_null_are_written_as_javascript_writes_them() {
    assert_eq!(
        json_to_env(r#"{"A":30,"B":1.50,"C":true,"D":false,"E":1e21,"F":12345678901234567890,"G":-0,"H":0.1}"#)
            .unwrap(),
        "A=30\nB=1.5\nC=true\nD=false\nE=1e+21\nF=12345678901234567000\nG=0\nH=0.1"
    );
    assert_eq!(json_to_env(r#"{"A":null}"#).unwrap(), "A=\"\"");
}

#[test]
fn a_value_that_could_be_misread_is_quoted() {
    for (value, written) in [
        ("", "A=\"\""),
        ("a b", "A=\"a b\""),
        ("a\\tb", "A=\"a\\\\tb\""),
        ("a\\nb", "A=\"a\\\\nb\""),
        ("x\"y", "A=\"x\\\"y\""),
        ("it's", "A=\"it's\""),
        ("#c", "A=\"#c\""),
        ("a=b", "A=\"a=b\""),
        ("a\\b", "A=\"a\\\\b\""),
        ("a\u{a0}b", "A=\"a\u{a0}b\""),
        ("a\u{feff}b", "A=\"a\u{feff}b\""),
        ("a\u{2028}b", "A=\"a\u{2028}b\""),
    ] {
        let json = serde_json::json!({ "A": value }).to_string();
        assert_eq!(json_to_env(&json).unwrap(), written, "{value:?}");
    }
    // `\s` in JavaScript leaves U+0085 alone, so it is not a reason to quote.
    assert_eq!(json_to_env("{\"A\":\"a\u{85}b\"}").unwrap(), "A=a\u{85}b");
    for plain in [
        "bar",
        "postgres://h:5432/db",
        "a-b_c.d",
        "日本語",
        "a`b",
        "a$b",
    ] {
        let json = serde_json::json!({ "A": plain }).to_string();
        assert_eq!(
            json_to_env(&json).unwrap(),
            format!("A={plain}"),
            "{plain:?}"
        );
    }
}

#[test]
fn the_keys_are_written_as_they_are() {
    assert_eq!(
        json_to_env(r#"{"a b":"1","":"2","x=y":"3"}"#).unwrap(),
        "a b=1\n=2\n\"x=y\"=3"
    );
}

#[test]
fn an_empty_object_is_empty_text() {
    assert_eq!(json_to_env("{}").unwrap(), "");
}

#[test]
fn the_keys_that_read_as_indexes_come_first() {
    assert_eq!(
        json_to_env(r#"{"b":"1","2":"2","1":"3"}"#).unwrap(),
        "1=3\n2=2\nb=1"
    );
}

/// `JSON.parse` keeps the place of the first of a repeated key, and the value of the last.
#[test]
fn a_repeated_key_keeps_its_first_place_and_its_last_value() {
    assert_eq!(
        json_to_env(r#"{"A":"1","B":"2","A":"3"}"#).unwrap(),
        "A=3\nB=2"
    );
}

#[test]
fn a_nested_value_is_refused_by_its_key() {
    let message = |key: &str| {
        format!(
            "Value for \"{key}\" is a nested object/array — .env only supports flat key=value pairs"
        )
    };
    assert_eq!(json_to_env(r#"{"A":1,"db":{"x":1}}"#), Err(message("db")));
    assert_eq!(json_to_env(r#"{"A":1,"list":[1]}"#), Err(message("list")));
    assert_eq!(json_to_env(r#"{"z":[],"2":{}}"#), Err(message("2")));
}

#[test]
fn a_json_value_that_is_not_an_object_is_refused() {
    for other in ["[1]", "[]", "null", "42", "\"s\"", "true"] {
        assert_eq!(
            json_to_env(other),
            Err("Input must be a JSON object".to_owned()),
            "{other}"
        );
    }
}

#[test]
fn a_blank_source_and_a_broken_one_are_refused() {
    assert_eq!(json_to_env(" \n"), Err("Empty input".to_owned()));
    assert_eq!(
        json_to_env("{bad"),
        Err("key must be a string at line 1 column 2".to_owned())
    );
    // `JSON.parse` takes JSON's whitespace only.
    assert!(json_to_env("\u{a0}{}").is_err());
    assert_eq!(json_to_env(" \t\r\n{}\n").unwrap(), "");
}

/// JavaScript holds a lone surrogate in a string. Rust text cannot, so the JSON that has one is refused.
#[test]
fn a_lone_surrogate_is_refused() {
    assert!(
        json_to_env(r#"{"A":"\ud800"}"#)
            .unwrap_err()
            .contains("hex escape")
    );
}

#[test]
fn a_yaml_mapping_read_as_json_is_written_the_same() {
    assert_eq!(
        mapping_to_env("{\n  \"A\": \"x y\",\n  \"B\": 2\n}").unwrap(),
        "A=\"x y\"\nB=2"
    );
}

#[test]
fn a_yaml_source_that_is_not_a_mapping_is_refused() {
    for other in ["[1]", "null", "3", "\"s\"", "not json"] {
        assert_eq!(
            mapping_to_env(other),
            Err("Input must be a YAML mapping".to_owned()),
            "{other}"
        );
    }
    assert!(
        mapping_to_env(r#"{"a":{"b":1}}"#)
            .unwrap_err()
            .starts_with("Value for \"a\" is a nested")
    );
}

#[test]
fn a_mapping_nested_past_the_parsers_depth_is_refused_as_nested() {
    let json = format!("{{\"a\":{}1{}}}", "[".repeat(130), "]".repeat(130));
    assert_eq!(
        mapping_to_env(&json),
        Err("A value is nested too deeply — .env only supports flat key=value pairs".to_owned())
    );
}

/// The two floats `main`'s `parsers` wasm reads wrongly (#754): `json_to_env`
/// reads a number as `JSON.parse` does, correctly rounded, and writes it as
/// JavaScript does.
#[test]
fn the_two_floats_the_json_xml_port_found_are_written_as_javascript_writes_them() {
    assert_eq!(
        json_to_env(r#"{"A":1.0000000000000003,"B":1.7976931348623158e308}"#).unwrap(),
        "A=1.0000000000000002\nB=1.7976931348623157e+308"
    );
    assert_eq!(
        mapping_to_env(r#"{"A":1.0000000000000003,"B":1.7976931348623158e308}"#).unwrap(),
        "A=1.0000000000000002\nB=1.7976931348623157e+308"
    );
}
