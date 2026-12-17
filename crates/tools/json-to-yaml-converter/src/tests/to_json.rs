//! `yamlToJson` and `getYamlParseError` in `src/utils/yaml.spec.ts`: each case
//! is named for the one it holds.

use super::*;
use crate::tests::to_json;

#[test]
fn simple_yaml_is_formatted_json() {
    assert_eq!(
        to_json("name: John\nage: 30"),
        "{\n  \"name\": \"John\",\n  \"age\": 30\n}"
    );
}

#[test]
fn nested_yaml_is_nested_json() {
    let parsed: serde_json::Value = serde_json::from_str(&to_json("a:\n  b:\n    c: 1")).unwrap();
    assert_eq!(parsed["a"]["b"]["c"], 1);
}

#[test]
fn yaml_arrays_are_json_arrays() {
    let parsed: serde_json::Value =
        serde_json::from_str(&to_json("items:\n  - 1\n  - 2\n  - 3")).unwrap();
    assert_eq!(parsed["items"], serde_json::json!([1, 2, 3]));
}

#[test]
fn a_block_scalar_is_a_multiline_string() {
    let parsed: serde_json::Value =
        serde_json::from_str(&to_json("text: |\n  line one\n  line two")).unwrap();
    let text = parsed["text"].as_str().unwrap();
    assert!(text.contains("line one"));
    assert!(text.contains("line two"));
}

/// `should support custom indent`: the Tool has no control for it, so it is
/// two spaces, as `main` calls `yamlToJson` with its default.
#[test]
fn the_json_is_indented_by_two_spaces() {
    assert_eq!(to_json("a: 1"), "{\n  \"a\": 1\n}");
}

/// `should throw on invalid YAML` and `should return error message for invalid
/// YAML`: the narrated message names the format and the reason.
#[test]
fn invalid_yaml_is_narrated() {
    let error = yaml_to_json_text("key: [unclosed").unwrap_err();
    assert!(error.starts_with("Invalid YAML: "), "{error}");
    assert_eq!(
        Some(error),
        get_yaml_parse_error("key: [unclosed").map(|reason| format!("Invalid YAML: {reason}"))
    );
}

#[test]
fn valid_yaml_has_no_parse_error() {
    assert_eq!(get_yaml_parse_error("name: John"), None);
}

/// The aliases below would be a billion strings if they were expanded: each
/// level lists the one before it nine times. `main` keeps an anchor and an
/// alias as the text they are written as, so the answer is as long as the
/// source.
#[test]
fn a_pile_of_aliases_is_not_expanded() {
    let first =
        "a0: &a0 [\"lol\", \"lol\", \"lol\", \"lol\", \"lol\", \"lol\", \"lol\", \"lol\", \"lol\"]";
    let levels = (1..=9).map(|level| {
        let aliases = vec![format!("*a{}", level - 1); 9].join(", ");
        format!("a{level}: &a{level} [{aliases}]")
    });
    let source = std::iter::once(first.to_owned())
        .chain(levels)
        .collect::<Vec<_>>()
        .join("\n");
    let json = to_json(&source);
    assert!(json.len() < 4_000, "{}", json.len());
    assert!(json.contains("\"a9\": \"&a9 [*a8, *a8, *a8"));
}
