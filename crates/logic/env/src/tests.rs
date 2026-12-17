//! `main`'s `src/utils/env.spec.ts`, and the cases that spec does not hold, which
//! the Tool's corpus checks against `main` itself.

use super::*;

mod dotenv;
mod numbers;
mod parsing;
mod writing;
mod yaml;
mod yaml_round_trip;

fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_source_becomes_pretty_json_with_the_values_as_text() {
    let converted = env_to_json("FOO=bar\nBAZ=123").unwrap();
    assert_eq!(
        converted.text,
        "{\n  \"FOO\": \"bar\",\n  \"BAZ\": \"123\"\n}"
    );
    assert_eq!(converted.warnings, Vec::<String>::new());
}

#[test]
fn a_source_becomes_compact_json_for_the_yaml_writer() {
    let converted = env_to_compact_json("FOO=bar\nBAZ=123").unwrap();
    assert_eq!(converted.text, r#"{"FOO":"bar","BAZ":"123"}"#);
}

#[test]
fn the_warnings_come_with_the_json() {
    let converted = env_to_json("A=1\nnonsense\n=2").unwrap();
    assert_eq!(converted.text, "{\n  \"A\": \"1\"\n}");
    assert_eq!(
        converted.warnings,
        ["Line 2: malformed (no = sign)", "Line 3: empty key"]
    );
    let compact = env_to_compact_json("A=1\nnonsense").unwrap();
    assert_eq!(compact.warnings, ["Line 2: malformed (no = sign)"]);
}

#[test]
fn a_source_with_no_entry_is_an_empty_object() {
    assert_eq!(env_to_json("# nothing").unwrap().text, "{}");
    assert_eq!(env_to_compact_json("# nothing").unwrap().text, "{}");
}

#[test]
fn a_blank_source_is_refused_by_both_writers() {
    assert_eq!(env_to_json(" \n\t").unwrap_err(), "Empty input");
    assert_eq!(env_to_compact_json("").unwrap_err(), "Empty input");
}

/// A repeated key keeps the place of its first line and the value of its last.
#[test]
fn a_repeated_key_keeps_its_first_place_and_its_last_value() {
    let converted = env_to_compact_json("A=1\nB=2\nA=3").unwrap();
    assert_eq!(converted.text, r#"{"A":"3","B":"2"}"#);
}

/// An object keeps the keys that read as array indexes ahead of the others.
#[test]
fn a_key_that_reads_as_an_index_comes_first_as_in_javascript() {
    let converted =
        env_to_compact_json("B=1\n10=x\n2=y\nA=2\n01=z\n+3=w\n4294967295=m\n4294967294=n").unwrap();
    assert_eq!(
        converted.text,
        r#"{"2":"y","10":"x","4294967294":"n","B":"1","A":"2","01":"z","+3":"w","4294967295":"m"}"#
    );
}

/// `main` assigns each key to a plain object, where `__proto__` is no
/// property, so it drops it. This keeps it: a dropped key is lost data.
#[test]
fn a_proto_key_is_kept() {
    let converted = env_to_compact_json("__proto__=x\nA=1").unwrap();
    assert_eq!(converted.text, r#"{"__proto__":"x","A":"1"}"#);
}
