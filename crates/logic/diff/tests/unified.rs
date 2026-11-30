//! The unified format, as whole strings.

use logic_diff::create_unified_diff;

/// One line per character: `"ab"` is `"a\nb\n"`.
fn lines(text: &str) -> String {
    text.chars().flat_map(|c| [c, '\n']).collect()
}

/// The diff with the two header lines taken off.
fn hunks(old: &str, new: &str, context: u32) -> String {
    let diff = create_unified_diff(old, new, context);
    match diff.strip_prefix("--- text\n+++ text\n") {
        Some(hunks) => hunks.to_string(),
        None => unreachable!("no header in {diff:?}"),
    }
}

#[test]
fn a_whole_diff() {
    assert_eq!(
        create_unified_diff("hello\n", "world\n", 3),
        "--- text\n+++ text\n@@ -1,1 +1,1 @@\n-hello\n+world\n"
    );
}

#[test]
fn identical_texts_give_the_header_alone() {
    assert_eq!(
        create_unified_diff("same\n", "same\n", 3),
        "--- text\n+++ text\n"
    );
}

#[test]
fn two_empty_texts_give_nothing() {
    assert_eq!(create_unified_diff("", "", 3), "");
}

#[test]
fn added_and_removed_lines() {
    assert_eq!(hunks("a\n", "a\nb\n", 3), "@@ -1,1 +1,2 @@\n a\n+b\n");
    assert_eq!(hunks("a\nb\n", "a\n", 3), "@@ -1,2 +1,1 @@\n a\n-b\n");
}

/// A side with no lines in the hunk starts at the line after, not before.
#[test]
fn an_empty_side() {
    assert_eq!(hunks("", "a\nb\n", 3), "@@ -1,0 +1,2 @@\n+a\n+b\n");
    assert_eq!(hunks("a\nb\n", "", 3), "@@ -1,2 +1,0 @@\n-a\n-b\n");
}

#[test]
fn a_last_line_without_a_newline_is_marked() {
    assert_eq!(
        hunks("a", "b", 3),
        "@@ -1,1 +1,1 @@\n-a\n\\ No newline at end of file\n+b\n\\ No newline at end of file\n"
    );
    assert_eq!(
        hunks("a\nb", "a\nc", 3),
        "@@ -1,2 +1,2 @@\n a\n-b\n\\ No newline at end of file\n+c\n\\ No newline at end of file\n"
    );
    assert_eq!(
        hunks("a\nb\n", "a\nb", 3),
        "@@ -1,2 +1,2 @@\n a\n-b\n+b\n\\ No newline at end of file\n"
    );
    assert_eq!(
        hunks("a", "a\n", 0),
        "@@ -1,1 +1,1 @@\n-a\n\\ No newline at end of file\n+a\n"
    );
}

#[test]
fn changes_far_apart_get_a_hunk_each() {
    assert_eq!(
        hunks(&lines("abcdefghijkl"), &lines("aXcdefghijYl"), 3),
        "@@ -1,5 +1,5 @@\n a\n-b\n+X\n c\n d\n e\n\
         @@ -8,5 +8,5 @@\n h\n i\n j\n-k\n+Y\n l\n"
    );
}

/// Six unchanged lines between two changes are both contexts of 3, so the
/// hunks touch and merge. Seven leave a gap.
#[test]
fn hunks_merge_when_their_contexts_touch() {
    assert_eq!(
        hunks(&lines("abcdefghijkl"), &lines("aXcdefghYjkl"), 3),
        "@@ -1,12 +1,12 @@\n a\n-b\n+X\n c\n d\n e\n f\n g\n h\n-i\n+Y\n j\n k\n l\n"
    );
    assert_eq!(
        hunks(&lines("abcdefghijkl"), &lines("aXcdefghiYkl"), 3),
        "@@ -1,5 +1,5 @@\n a\n-b\n+X\n c\n d\n e\n\
         @@ -7,6 +7,6 @@\n g\n h\n i\n-j\n+Y\n k\n l\n"
    );
    assert_eq!(
        hunks(&lines("abcdefghijkl"), &lines("aXcdYfghijkl"), 1),
        "@@ -1,6 +1,6 @@\n a\n-b\n+X\n c\n d\n-e\n+Y\n f\n"
    );
    assert_eq!(
        hunks(&lines("abcdefghijkl"), &lines("aXcdeYghijkl"), 1),
        "@@ -1,3 +1,3 @@\n a\n-b\n+X\n c\n@@ -5,3 +5,3 @@\n e\n-f\n+Y\n g\n"
    );
}

#[test]
fn a_hunk_with_no_context_numbers_both_sides() {
    let old = lines("abcde");
    for (new, expected) in [
        ("abXde", "@@ -3,1 +3,1 @@\n-c\n+X\n"),
        ("abXcde", "@@ -3,0 +3,1 @@\n+X\n"),
        ("abde", "@@ -3,1 +3,0 @@\n-c\n"),
        ("Xabcde", "@@ -1,0 +1,1 @@\n+X\n"),
        ("bcde", "@@ -1,1 +1,0 @@\n-a\n"),
        ("abcdeX", "@@ -6,0 +6,1 @@\n+X\n"),
    ] {
        assert_eq!(hunks(&old, &lines(new), 0), expected, "new: {new}");
    }
}

/// Earlier additions and removals move one side's numbers and not the other's.
#[test]
fn line_numbers_drift_apart() {
    let old = lines("abcdefg");
    let new = lines("XXabcefYYg");
    assert_eq!(
        hunks(&old, &new, 0),
        "@@ -1,0 +1,2 @@\n+X\n+X\n@@ -4,1 +6,0 @@\n-d\n@@ -7,0 +8,2 @@\n+Y\n+Y\n"
    );
    assert_eq!(
        hunks(&old, &new, 1),
        "@@ -1,1 +1,3 @@\n+X\n+X\n a\n@@ -3,5 +5,6 @@\n c\n-d\n e\n f\n+Y\n+Y\n g\n"
    );
}

#[test]
fn context_stops_at_the_ends_of_the_text() {
    let old = lines("abcdefg");
    let new = lines("abXefg");
    assert_eq!(
        hunks(&old, &new, 2),
        "@@ -1,6 +1,5 @@\n a\n b\n-c\n-d\n+X\n e\n f\n"
    );
    assert_eq!(
        hunks(&old, &new, 100),
        "@@ -1,7 +1,6 @@\n a\n b\n-c\n-d\n+X\n e\n f\n g\n"
    );
}

#[test]
fn ties_between_shortest_scripts() {
    assert_eq!(
        hunks(&lines("abcabba"), &lines("cbabac"), 3),
        "@@ -1,7 +1,6 @@\n-a\n-b\n c\n+b\n a\n b\n-b\n a\n+c\n"
    );
}
