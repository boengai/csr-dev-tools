//! `main`'s `src/utils/regex.spec.ts` cases for `buildHighlightSegments` and
//! `formatMatchesForCopy`, under their names, and the worker's request and
//! result. The `executeRegex` cases are the worker's own
//! (`crates/bridges/js/src/worker-regex.spec.ts`).

use super::*;

fn found(text: &str, index: usize) -> Match {
    Match {
        full_match: text.to_owned(),
        index,
        ..Match::default()
    }
}

fn parts(segments: &[Segment]) -> Vec<(bool, &str)> {
    segments
        .iter()
        .map(|segment| (segment.is_match, segment.text.as_str()))
        .collect()
}

#[test]
fn should_split_text_into_match_and_non_match_segments() {
    let matches = [found("123", 4), found("456", 12)];
    assert_eq!(
        parts(&highlight("abc 123 def 456 ghi", &matches)),
        [
            (false, "abc "),
            (true, "123"),
            (false, " def "),
            (true, "456"),
            (false, " ghi"),
        ]
    );
}

#[test]
fn should_return_single_non_match_segment_when_no_matches() {
    assert_eq!(
        parts(&highlight("hello world", &[])),
        [(false, "hello world")]
    );
}

#[test]
fn should_handle_match_at_start_of_text() {
    assert_eq!(
        parts(&highlight("abc def", &[found("abc", 0)])),
        [(true, "abc"), (false, " def")]
    );
}

#[test]
fn should_handle_match_at_end_of_text() {
    assert_eq!(
        parts(&highlight("abc def", &[found("def", 4)])),
        [(false, "abc "), (true, "def")]
    );
}

#[test]
fn should_handle_adjacent_matches() {
    assert_eq!(
        parts(&highlight("abcd", &[found("ab", 0), found("cd", 2)])),
        [(true, "ab"), (true, "cd")]
    );
}

#[test]
fn a_match_of_no_length_highlights_nothing() {
    let matches = [found("", 0), found("b", 1), found("", 2), found("", 3)];
    assert_eq!(
        parts(&highlight("abc", &matches)),
        [(false, "a"), (true, "b"), (false, "c")]
    );
    assert_eq!(parts(&highlight("ab", &[found("", 1)])), [(false, "ab")]);
}

#[test]
fn an_index_counts_utf_16_units_not_bytes_or_characters() {
    // The emoji is two units, one character and four bytes.
    assert_eq!(
        parts(&highlight("é😀 ab😀", &[found("ab", 4), found("😀", 6)])),
        [(false, "é😀 "), (true, "ab"), (true, "😀")]
    );
}

#[test]
fn a_cut_through_a_pair_leaves_the_character_with_the_half_before_it() {
    // A match that ends between the halves takes the character.
    assert_eq!(
        parts(&highlight("a😀b", &[found("a\u{fffd}", 0)])),
        [(true, "a😀"), (false, "b")]
    );
    // One that starts between them does not.
    assert_eq!(
        parts(&highlight("a😀b", &[found("\u{fffd}b", 2)])),
        [(false, "a😀"), (true, "b")]
    );
    // `.` over a pair is two matches, and the second has nothing left to mark.
    let halves = [found("\u{fffd}", 0), found("\u{fffd}", 1), found("b", 2)];
    assert_eq!(
        parts(&highlight("😀b", &halves)),
        [(true, "😀"), (true, "b")]
    );
}

#[test]
fn a_match_past_the_end_marks_nothing() {
    assert_eq!(parts(&highlight("ab", &[found("z", 9)])), [(false, "ab")]);
}

#[test]
fn an_empty_text_has_no_segment() {
    assert_eq!(parts(&highlight("", &[])), []);
}

#[test]
fn should_format_matches_with_groups_for_clipboard() {
    let matches = [Match {
        groups: vec![Some("hello".to_owned()), Some("world".to_owned())],
        ..found("hello@world", 0)
    }];
    assert_eq!(
        copy_text(&matches),
        "Match 1: \"hello@world\" at index 0\n  Group 1: hello\n  Group 2: world"
    );
}

#[test]
fn should_return_empty_string_for_no_matches() {
    assert_eq!(copy_text(&[]), "");
}

#[test]
fn copy_writes_every_match_and_undefined_for_a_group_that_took_no_part() {
    let matches = [
        Match {
            groups: vec![Some("a".to_owned()), None, Some(String::new())],
            named_groups: Some(vec![
                ("z".to_owned(), Some("a".to_owned())),
                ("port".to_owned(), None),
            ]),
            ..found("a", 0)
        },
        found("", 2),
    ];
    assert_eq!(
        copy_text(&matches),
        "Match 1: \"a\" at index 0\n  Group 1: a\n  Group 2: undefined\n  Group 3: \n  z: a\n  port: undefined\n\nMatch 2: \"\" at index 2"
    );
}

#[test]
fn the_request_is_the_pattern_the_flags_and_the_text_in_json() {
    let sent: serde_json::Value =
        serde_json::from_str(&request("\\d+\"", "gim", "a\n😀\u{0}")).unwrap();
    assert_eq!(
        sent,
        serde_json::json!({ "pattern": "\\d+\"", "flags": "gim", "text": "a\n😀\u{0}" })
    );
}

#[test]
fn the_result_is_read_as_the_worker_writes_it() {
    let json = r#"{"capped":true,"error":null,"matches":[{"fullMatch":"a@b","groups":["a",null],"index":7,"namedGroups":[["user","a"],["port",null]]},{"fullMatch":"","groups":[],"index":9,"namedGroups":null}]}"#;
    assert_eq!(
        read(json),
        Some(Answer {
            capped: true,
            error: None,
            matches: vec![
                Match {
                    full_match: "a@b".to_owned(),
                    groups: vec![Some("a".to_owned()), None],
                    index: 7,
                    named_groups: Some(vec![
                        ("user".to_owned(), Some("a".to_owned())),
                        ("port".to_owned(), None),
                    ]),
                },
                found("", 9),
            ],
        })
    );
    // A match of no groups has an empty list, not a missing one.
    assert_eq!(
        read(json).unwrap().matches[1].groups,
        Vec::<Option<String>>::new()
    );
}

#[test]
fn an_error_of_the_pattern_is_in_the_result() {
    let json = r#"{"capped":false,"error":"Invalid regular expression: /(/g: Unterminated group","matches":[]}"#;
    let answer = read(json).unwrap();
    assert_eq!(
        answer.error.as_deref(),
        Some("Invalid regular expression: /(/g: Unterminated group")
    );
    assert!(!answer.capped && answer.matches.is_empty());
    assert_eq!(read("not a result"), None);
}
