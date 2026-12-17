//! `compare` fails each way it can, with the message a reader needs, and passes
//! when the two sides agree.

use super::contract::{HANDOFF_EXCEPTION, compare};

/// A key list shaped like `keys.json`: patterns without a `key`, rows, and a
/// `neverSaved` Tool with a `keys` list of its own, which must not be read.
fn list(keys: &[&str]) -> String {
    let rows: Vec<String> = keys
        .iter()
        .map(|key| {
            format!(
                r#"{{"key": "{key}", "owner": "key", "note": "a [bracket] and \"key\": \"x\""}}"#
            )
        })
        .collect();
    format!(
        r#"{{"about": "x", "patterns": [{{"name": "codec-mode", "pattern": "csr-dev-tools-<m>-mode"}}],
        "keys": [{}],
        "neverSaved": [{{"tool": "aes", "keys": ["csr-dev-tools-aes-mode"]}}]}}"#,
        rows.join(",")
    )
}

const A: &str = "csr-dev-tools-a";
const B: &str = "csr-dev-tools-b";
const C: &str = "csr-dev-tools-c";

#[test]
fn a_table_and_a_list_that_agree_pass() {
    assert_eq!(
        compare(&[A, B], &list(&[A, B, HANDOFF_EXCEPTION])),
        Vec::<String>::new()
    );
}

#[test]
fn a_key_missing_from_the_table_fails() {
    assert_eq!(
        compare(&[A], &list(&[A, B, HANDOFF_EXCEPTION])),
        ["csr-dev-tools-b is in keys.json but not in the storage-key table"]
    );
}

#[test]
fn a_key_missing_from_the_list_fails() {
    assert_eq!(
        compare(&[A, B], &list(&[A, HANDOFF_EXCEPTION])),
        ["csr-dev-tools-b is in the storage-key table but not in keys.json"]
    );
}

#[test]
fn a_list_with_extra_keys_fails_on_each_in_order() {
    assert_eq!(
        compare(&[A], &list(&[C, A, B, HANDOFF_EXCEPTION])),
        [
            "csr-dev-tools-b is in keys.json but not in the storage-key table",
            "csr-dev-tools-c is in keys.json but not in the storage-key table",
        ]
    );
}

#[test]
fn a_key_listed_twice_fails() {
    assert_eq!(
        compare(&[A], &list(&[A, A, HANDOFF_EXCEPTION])),
        ["csr-dev-tools-a is listed twice in keys.json"]
    );
}

#[test]
fn the_handoff_exception_fails_once_the_table_has_the_key() {
    assert_eq!(
        compare(&[A, HANDOFF_EXCEPTION], &list(&[A, HANDOFF_EXCEPTION])),
        [format!(
            "{HANDOFF_EXCEPTION} is in the storage-key table now: it is no longer an exception, so remove HANDOFF_EXCEPTION"
        )]
    );
}

#[test]
fn the_handoff_exception_fails_when_the_list_drops_the_key() {
    assert_eq!(
        compare(&[A], &list(&[A])),
        [format!(
            "{HANDOFF_EXCEPTION} is the handoff exception but keys.json does not list it"
        )]
    );
}

#[test]
fn only_the_top_level_list_counts() {
    // `csr-dev-tools-aes-mode` sits under `neverSaved`, and each row's note and
    // owner spell `key` as text: none of them is a key.
    assert_eq!(
        compare(&[A], &list(&[A, HANDOFF_EXCEPTION])),
        Vec::<String>::new()
    );
}

#[test]
fn a_second_keys_list_or_a_second_key_in_a_row_fails() {
    let two_lists =
        r#"{"keys": [{"key": "csr-dev-tools-a"}], "keys": [{"key": "csr-dev-tools-b"}]}"#;
    assert_eq!(
        compare(&[A], two_lists),
        ["keys.json cannot be read: keys.json has two top-level `keys` lists"]
    );
    let two_keys =
        r#"{"keys": [{"key": "csr-dev-tools-a", "n": {"x": 1}, "key": "csr-dev-tools-b"}]}"#;
    assert_eq!(
        compare(&[A], two_keys),
        ["keys.json cannot be read: a row of keys.json has two `key` properties"]
    );
}

#[test]
fn a_list_that_cannot_be_read_fails_with_one_message() {
    let broken = compare(&[A], r#"{"keys": [{"key": "csr-dev-tools-a"#);
    assert_eq!(
        broken,
        ["keys.json cannot be read: a string is never closed"]
    );
    let none = compare(&[A], r#"{"other": []}"#);
    assert_eq!(
        none,
        ["keys.json cannot be read: keys.json has no top-level `keys` list"]
    );
}
