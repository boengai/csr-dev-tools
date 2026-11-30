//! Line and word diffs, as whole change lists.

use logic_diff::{DiffChange, diff_lines, diff_words};

fn change(added: bool, removed: bool, value: &str) -> DiffChange {
    DiffChange {
        added,
        removed,
        value: value.to_string(),
    }
}

fn same(value: &str) -> DiffChange {
    change(false, false, value)
}

fn add(value: &str) -> DiffChange {
    change(true, false, value)
}

fn del(value: &str) -> DiffChange {
    change(false, true, value)
}

#[test]
fn identical_lines_are_one_unchanged_run() {
    assert_eq!(
        diff_lines("hello\nworld\n", "hello\nworld\n"),
        [same("hello\nworld\n")]
    );
    assert_eq!(
        diff_lines("hello\nworld", "hello\nworld"),
        [same("hello\nworld")]
    );
}

#[test]
fn completely_different_lines_are_removed_then_added() {
    assert_eq!(
        diff_lines("alpha\nbeta\n", "gamma\ndelta\n"),
        [del("alpha\nbeta\n"), add("gamma\ndelta\n")]
    );
    assert_eq!(
        diff_lines("a\nb\nc\n", "x\ny\nz\n"),
        [del("a\nb\nc\n"), add("x\ny\nz\n")]
    );
    assert_eq!(diff_lines("x\n", "y\n"), [del("x\n"), add("y\n")]);
    assert_eq!(
        diff_lines("x\n", "a\nb\nc\n"),
        [del("x\n"), add("a\nb\nc\n")]
    );
    assert_eq!(
        diff_lines("a\nb\nc\n", "x\n"),
        [del("a\nb\nc\n"), add("x\n")]
    );
}

#[test]
fn added_and_removed_lines() {
    assert_eq!(
        diff_lines("line1\n", "line1\nline2\n"),
        [same("line1\n"), add("line2\n")]
    );
    assert_eq!(
        diff_lines("line1\nline2\n", "line1\n"),
        [same("line1\n"), del("line2\n")]
    );
}

#[test]
fn mixed_changes() {
    assert_eq!(
        diff_lines("a\nb\nc\n", "a\nx\nc\n"),
        [same("a\n"), del("b\n"), add("x\n"), same("c\n")]
    );
    assert_eq!(
        diff_lines(
            "line1\nline2\nline3\nline4\n",
            "line1\nmodified\nline3\nline4\nnew line\n"
        ),
        [
            same("line1\n"),
            del("line2\n"),
            add("modified\n"),
            same("line3\nline4\n"),
            add("new line\n"),
        ]
    );
}

#[test]
fn empty_sides() {
    assert_eq!(diff_lines("", "new line\n"), [add("new line\n")]);
    assert_eq!(diff_lines("old line\n", ""), [del("old line\n")]);
    assert_eq!(diff_lines("", ""), []);
    assert_eq!(diff_words("", ""), []);
    assert_eq!(diff_words("", "a b"), [add("a b")]);
    assert_eq!(diff_words("a b", ""), [del("a b")]);
}

#[test]
fn unicode_lines() {
    assert_eq!(
        diff_lines("hello 🌍\n", "hello 🌍\nnew 日本語\n"),
        [same("hello 🌍\n"), add("new 日本語\n")]
    );
}

#[test]
fn a_line_ending_is_part_of_the_line() {
    assert_eq!(
        diff_lines("hello\n", "hello"),
        [del("hello\n"), add("hello")]
    );
    assert_eq!(
        diff_lines("a\r\nb\r\n", "a\nb\r\n"),
        [del("a\r\n"), add("a\n"), same("b\r\n")]
    );
    assert_eq!(diff_lines("\n\n", "\n"), [same("\n"), del("\n")]);
    assert_eq!(diff_lines("a", "b"), [del("a"), add("b")]);
}

#[test]
fn one_changed_line_among_a_thousand() {
    let lines: Vec<String> = (0..1000).map(|i| format!("line {i}\n")).collect();
    let mut changed = lines.clone();
    changed[500] = "changed\n".to_string();
    assert_eq!(
        diff_lines(&lines.concat(), &changed.concat()),
        [
            same(&lines[..500].concat()),
            del("line 500\n"),
            add("changed\n"),
            same(&lines[501..].concat()),
        ]
    );
}

/// Where several shortest edit scripts exist, these pin the one chosen.
#[test]
fn ties_between_shortest_scripts() {
    assert_eq!(
        diff_lines("a\nb\nc\na\nb\nb\na\n", "c\nb\na\nb\na\nc\n"),
        [
            del("a\nb\n"),
            same("c\n"),
            add("b\n"),
            same("a\nb\n"),
            del("b\n"),
            same("a\n"),
            add("c\n"),
        ]
    );
    assert_eq!(
        diff_lines("a\nb\n", "b\na\n"),
        [del("a\n"), same("b\n"), add("a\n")]
    );
    assert_eq!(
        diff_lines("x\na\nb\ny\n", "a\nb\na\nb\n"),
        [del("x\n"), same("a\nb\n"), del("y\n"), add("a\nb\n")]
    );
}

#[test]
fn words() {
    assert_eq!(
        diff_words("hello world", "hello earth"),
        [same("hello "), del("world"), add("earth")]
    );
    assert_eq!(
        diff_words("hello world", "hello world"),
        [same("hello world")]
    );
    assert_eq!(
        diff_words("one two three", "three two one"),
        [
            del("one"),
            add("three"),
            same(" two "),
            del("three"),
            add("one"),
        ]
    );
}

#[test]
fn runs_of_whitespace_are_tokens_of_their_own() {
    assert_eq!(
        diff_words("hello  world", "hello world"),
        [same("hello"), del("  "), add(" "), same("world")]
    );
    assert_eq!(
        diff_words("  lead", "lead  "),
        [del("  "), same("lead"), add("  ")]
    );
    assert_eq!(
        diff_words("\t x\n", "x"),
        [del("\t "), same("x"), del("\n")]
    );
}

#[test]
fn unicode_whitespace_splits_words_and_a_zero_width_space_does_not() {
    assert_eq!(
        diff_words("a\u{a0}b\u{3000}c", "a b c"),
        [
            same("a"),
            del("\u{a0}"),
            add(" "),
            same("b"),
            del("\u{3000}"),
            add(" "),
            same("c"),
        ]
    );
    assert_eq!(
        diff_words("日本 語", "日本語"),
        [del("日本 語"), add("日本語")]
    );
    assert_eq!(
        diff_words("a\u{200b}b c", "a\u{200b}b d"),
        [same("a\u{200b}b "), del("c"), add("d")]
    );
}
