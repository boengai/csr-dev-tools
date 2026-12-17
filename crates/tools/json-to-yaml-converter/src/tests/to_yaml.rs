//! `jsonToYaml` in `src/utils/yaml.spec.ts`: each case is named for the one it holds.

use super::*;
use crate::tests::to_yaml;

#[test]
fn a_simple_object_is_pairs() {
    let yaml = to_yaml("{\"name\":\"John\",\"age\":30}");
    assert!(yaml.contains("name: John"));
    assert!(yaml.contains("age: 30"));
    assert_eq!(yaml, "name: John\nage: 30\n");
}

#[test]
fn nested_objects_are_indented() {
    let yaml = to_yaml("{\"a\":{\"b\":{\"c\":1}}}");
    assert!(yaml.contains("a:"));
    assert!(yaml.contains("  b:"));
    assert!(yaml.contains("    c: 1"));
}

#[test]
fn arrays_are_list_items() {
    let yaml = to_yaml("{\"items\":[1,2,3]}");
    assert!(yaml.contains("items:"));
    assert!(yaml.contains("  - 1"));
    assert_eq!(yaml, "items:\n  - 1\n  - 2\n  - 3\n");
}

#[test]
fn primitive_json_values_are_one_line() {
    assert!(to_yaml("\"hello\"").contains("hello"));
    assert!(to_yaml("42").contains("42"));
    assert!(to_yaml("true").contains("true"));
    assert!(to_yaml("null").contains("null"));
}

#[test]
fn special_characters_in_strings_are_kept() {
    assert_eq!(
        to_yaml("{\"msg\":\"hello\\nworld\"}"),
        "msg: \"hello\\nworld\"\n"
    );
}

#[test]
fn unicode_content_is_kept() {
    let yaml = to_yaml("{\"emoji\":\"🎉\",\"cjk\":\"日本語\"}");
    assert!(yaml.contains('🎉'));
    assert!(yaml.contains("日本語"));
}

/// The shell never converts a blank source (`isEmpty`), but the conversion's
/// own answer to one is `Empty input`, and so is the narrated one.
#[test]
fn an_empty_or_blank_source_is_empty_input() {
    for source in ["", "   "] {
        assert_eq!(
            json_to_yaml(source).unwrap_err(),
            "Empty input",
            "{source:?}"
        );
        assert_eq!(
            json_to_yaml_text(source).unwrap_err(),
            "Invalid JSON: Empty input",
            "{source:?}"
        );
        assert_eq!(yaml_to_json(source, INDENT).unwrap_err(), "Empty input");
        assert_eq!(
            yaml_to_json_text(source).unwrap_err(),
            "Invalid YAML: Empty input"
        );
    }
}

/// `main`'s message for JSON that does not parse is the narrated one.
#[test]
fn invalid_json_is_narrated() {
    assert_eq!(
        json_to_yaml_text("{invalid}").unwrap_err(),
        "Invalid JSON: key must be a string at line 1 column 2"
    );
}

#[test]
fn large_objects_keep_every_pair() {
    let pairs: Vec<_> = (0..100).map(|i| format!("\"key{i}\":{i}")).collect();
    let yaml = to_yaml(&format!("{{{}}}", pairs.join(",")));
    assert!(yaml.contains("key0: 0\n"));
    assert!(yaml.contains("key99: 99\n"));
    assert_eq!(yaml.lines().count(), 100);
}
