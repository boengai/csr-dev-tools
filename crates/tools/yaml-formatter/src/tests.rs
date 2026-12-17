//! What `main`'s `YamlFormatter.tsx`, `yaml.spec.ts` and the journeys do with
//! the source, through the Tool's own `compute`.

use ui::shells::transformer::Stored;

use super::fields::Fields;
use super::*;

mod bounds;
mod javascript;
mod saved;

/// What the Indent select and the Sort Keys box hold, as the shell holds them.
fn chosen(indent: &str, sort: bool) -> String {
    Picked::encode(indent, &[sort])
}

/// The YAML as the Tool opens: two spaces, keys in source order.
fn written(source: &str) -> Result<String, String> {
    format(source, &chosen("2", false))
}

/// `yaml.spec.ts` › formatYaml › should format valid YAML with default indent
/// (2 spaces).
#[test]
fn a_nested_map_is_written_with_two_spaces() {
    let text = written("a:\n    b: 1").unwrap();
    assert!(text.contains("a:"));
    assert!(text.contains("  b: 1"));
    assert_eq!(text, "a:\n  b: 1\n");
}

/// `yaml.spec.ts` › formatYaml › should format with 4-space indent.
#[test]
fn four_spaces_indent_by_four() {
    let text = format("a:\n  b: 1", &chosen("4", false)).unwrap();
    assert!(text.contains("    b: 1"));
    assert_eq!(text, "a:\n    b: 1\n");
}

/// `yaml.spec.ts` › formatYaml › should sort keys alphabetically when sortKeys
/// is true, and › should not sort keys when sortKeys is false. The journey
/// (`e2e/yaml-formatter.spec.ts` › sort keys option reorders keys
/// alphabetically) checks the same with the box.
#[test]
fn sort_keys_reorders_the_keys_and_off_keeps_them() {
    let sorted = format("z: 1\na: 2\nm: 3", &chosen("2", true)).unwrap();
    let lines: Vec<&str> = sorted.lines().collect();
    assert_eq!(lines, ["a: 2", "m: 3", "z: 1"]);
    let kept = format("z: 1\na: 2\nm: 3", &chosen("2", false)).unwrap();
    let lines: Vec<&str> = kept.lines().collect();
    assert_eq!(lines, ["z: 1", "a: 2", "m: 3"]);
}

/// `yaml.spec.ts` › formatYaml › should handle nested objects, and › should
/// handle arrays.
#[test]
fn nested_maps_and_arrays_are_written_as_block_yaml() {
    let nested = written("a:\n  b:\n    c: 1").unwrap();
    assert_eq!(nested, "a:\n  b:\n    c: 1\n");
    let items = written("items:\n  - 1\n  - 2\n  - 3").unwrap();
    assert!(items.contains("items:") && items.contains("  - 1"));
    assert_eq!(items, "items:\n  - 1\n  - 2\n  - 3\n");
}

/// `yaml.spec.ts` › formatYaml › should throw on empty string, and on a
/// whitespace-only string. The shell shows the empty state for a source that is
/// blank to JavaScript's `trim` and never asks, so what is asked is an error
/// that says so, as `main`'s is.
#[test]
fn a_blank_source_is_not_formatted() {
    assert_eq!(written(""), Err("Invalid YAML: Empty input".to_owned()));
    assert_eq!(written("   "), Err("Invalid YAML: Empty input".to_owned()));
}

/// `yaml.spec.ts` › formatYaml › should throw on invalid YAML, and the journey
/// › shows invalid YAML in the status slot (`key: [unclosed`).
#[test]
fn a_source_that_is_not_yaml_is_named_in_the_status_slot() {
    let error = written("key: [unclosed").unwrap_err();
    let reason = get_yaml_parse_error("key: [unclosed").unwrap();
    assert_eq!(error, format!("Invalid YAML: {reason}"));
}

/// `YamlFormatter.tsx`'s `compute` asks for the parse error first, so a source
/// that does not parse is `Invalid YAML` under an indent the writer refuses
/// too; a source that does parse is `Unable to format YAML` under one.
#[test]
fn an_indent_the_writer_refuses_is_unable_to_format_when_the_source_parses() {
    assert_eq!(
        format("a: 1", &chosen("17", false)),
        Err("Unable to format YAML".to_owned())
    );
    let error = format("a: [", &chosen("17", false)).unwrap_err();
    assert!(error.starts_with("Invalid YAML: "), "{error}");
    assert!(format("a: 1", &chosen("16", false)).is_ok());
}

/// A select that holds no number is two spaces, as a saved indent that is no
/// number is.
#[test]
fn an_indent_that_is_no_number_is_two_spaces() {
    assert_eq!(
        format("a:\n  b: 1", &chosen("x", false)),
        written("a:\n  b: 1")
    );
    assert_eq!(format("a:\n  b: 1", ""), written("a:\n  b: 1"));
}

/// `e2e/yaml-formatter.spec.ts` › formats valid YAML input, and › copy button
/// triggers toast notification: the sample the placeholder shows.
#[test]
fn the_placeholders_sample_formats_as_it_is_written() {
    assert_eq!(
        written("name: John\nage: 30\ntags:\n  - dev\n  - tools").unwrap(),
        "name: John\nage: 30\ntags:\n  - dev\n  - tools\n"
    );
    assert_eq!(
        written("name: John\nage: 30").unwrap(),
        "name: John\nage: 30\n"
    );
}

/// The output is text in the code field: markup in a source is written out as
/// the text it is.
#[test]
fn markup_in_a_source_is_text_in_the_output() {
    let text = written("a: <img src=x onerror=alert(1)>").unwrap();
    assert!(text.contains("<img src=x onerror=alert(1)>"), "{text}");
}

#[test]
fn the_tool_has_mains_controls() {
    let select = CONTROLS.select;
    assert_eq!(select.label, "Indent");
    let values: Vec<_> = select.options.iter().map(|o| (o.value, o.label)).collect();
    assert_eq!(values, [("2", "2 spaces"), ("4", "4 spaces")]);
    assert_eq!(select.initial, "2");
    assert_eq!(CONTROLS.check.label, "Sort Keys");
}
