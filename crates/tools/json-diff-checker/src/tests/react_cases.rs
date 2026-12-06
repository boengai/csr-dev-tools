//! The cases of `main`'s `src/utils/json-diff.spec.ts` that are about what the
//! Tool shows (`normalizeJson` of two texts, which differ or do not). Its
//! `deepSortJson` cases and the answers of `normalizeJson` and
//! `getJsonDiffError` alone are `logic-json-tools`' tests, which hold the same
//! inputs and outputs.

use ui::shells::comparator::{Diff, Mark};

use super::diff;

fn changes(shown: &Diff) -> usize {
    shown
        .rows
        .iter()
        .filter(|row| row.left.mark != Mark::Unchanged)
        .count()
}

fn shown(original: &str, modified: &str) -> Diff {
    diff(original, modified).unwrap()
}

fn texts(shown: &Diff, mark: Mark) -> Vec<String> {
    shown
        .rows
        .iter()
        .flat_map(|row| [&row.left, &row.right])
        .filter(|cell| cell.mark == mark)
        .map(|cell| cell.text.trim().to_owned())
        .collect()
}

#[test]
fn a_string_and_a_number_are_a_difference() {
    let shown = shown(r#"{"val": "123"}"#, r#"{"val": 123}"#);
    assert_eq!(texts(&shown, Mark::Removed), [r#""val": "123""#]);
    assert_eq!(texts(&shown, Mark::Added), [r#""val": 123"#]);
}

#[test]
fn arrays_with_the_same_content_in_another_order_are_no_difference() {
    assert_eq!(changes(&shown("[3, 1, 2]", "[1, 2, 3]")), 0);
    assert_eq!(
        changes(&shown(r#"[{"b":2},{"a":1}]"#, r#"[{"a":1},{"b":2}]"#)),
        0
    );
}

#[test]
fn a_change_deep_in_the_document_is_shown_at_its_line() {
    let shown = shown(r#"{"a":{"b":{"c":1}}}"#, r#"{"a":{"b":{"c":2}}}"#);
    assert_eq!(texts(&shown, Mark::Removed), [r#""c": 1"#]);
    assert_eq!(texts(&shown, Mark::Added), [r#""c": 2"#]);
}

#[test]
fn arrays_with_different_content_are_a_difference() {
    assert_eq!(changes(&shown("[1, 2, 3]", "[1, 2, 4]")), 1);
}

#[test]
fn null_and_the_string_null_are_a_difference() {
    let shown = shown(r#"{"val": null}"#, r#"{"val": "null"}"#);
    assert_eq!(texts(&shown, Mark::Removed), [r#""val": null"#]);
    assert_eq!(texts(&shown, Mark::Added), [r#""val": "null""#]);
}

#[test]
fn a_missing_key_and_an_added_key_are_differences() {
    let missing = shown(r#"{"a": 1, "b": 2}"#, r#"{"a": 1}"#);
    // `"a": 1,` loses its comma when `"b": 2` goes.
    assert_eq!(texts(&missing, Mark::Removed), [r#""a": 1,"#, r#""b": 2"#]);
    let added = shown(r#"{"a": 1}"#, r#"{"a": 1, "c": 3}"#);
    assert!(texts(&added, Mark::Added).contains(&r#""c": 3"#.to_owned()));
}

#[test]
fn empty_containers_are_one_line_each() {
    for text in ["{}", "[]"] {
        let shown = shown(text, text);
        assert_eq!(shown.rows.len(), 1);
        assert_eq!(shown.rows[0].left.text, text);
    }
}

#[test]
fn a_document_of_a_hundred_keys_is_read() {
    let keys: Vec<String> = (0..100).map(|i| format!("\"key{i}\":{i}")).collect();
    let text = format!("{{{}}}", keys.join(","));
    assert_eq!(shown(&text, &text).rows.len(), 102);
}
