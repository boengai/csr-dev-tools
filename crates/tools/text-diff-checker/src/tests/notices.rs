//! What the status slot says beside a diff that is not the whole of it.

use super::*;

fn numbered(prefix: &str, count: usize) -> String {
    (0..count).fold(String::new(), |text, i| text + &format!("{prefix}{i}\n"))
}

#[test]
fn rows_past_the_limit_are_said_to_be_cut() {
    let text = numbered("line ", MAX_ROWS + 1);
    let shown = diff(&text, &text).unwrap();
    assert_eq!(shown.rows.len(), MAX_ROWS);
    assert_eq!(
        shown.notices,
        ["Showing the first 3,000 of 3,001 rows. Copy has the whole unified diff."]
    );
    assert_eq!(shown.unified, "--- text\n+++ text\n");
}

#[test]
fn a_diff_that_is_not_the_shortest_says_what_it_is() {
    let (old, new) = (numbered("old ", 6_000), numbered("new ", 6_000));
    let shown = diff(&old, &new).unwrap();
    assert_eq!(shown.rows.len(), MAX_ROWS);
    assert_eq!(shown.notices.len(), 2);
    assert!(shown.notices[0].starts_with("The texts differ in so many places"));
    assert!(shown.notices[1].starts_with("Showing the first 3,000 of 6,000 rows."));
}

#[test]
fn a_diff_that_is_the_whole_of_it_says_nothing() {
    // The last row it keeps is the added one: 3,000 rows in all.
    let text = numbered("line ", MAX_ROWS - 1);
    assert_eq!(
        diff(&text, &(text.clone() + "last\n")).unwrap().notices,
        NONE
    );
}

/// A pair of lines of 300 words that all differ is 599 runs a side (the words
/// and the spaces between them), 1,198 a row: the budget of 20,000 runs is
/// 16 rows of them, and the 17th is drawn with no words marked.
#[test]
fn words_are_marked_in_the_rows_that_fit_the_budget_of_runs_and_it_is_said() {
    let line = |tag: char| {
        let words: Vec<String> = (0..300).map(|i| format!("{tag}{i}")).collect();
        format!("{}\n", words.join(" "))
    };
    let shown = diff(&line('a').repeat(30), &line('b').repeat(30)).unwrap();
    let marked = |row: &ui::shells::comparator::DiffRow| row.left.spans.is_some();
    let fitting = shown.rows.iter().take_while(|row| marked(row)).count();
    assert_eq!(fitting, 16);
    assert!(
        shown.rows[fitting..]
            .iter()
            .all(|row| row.left.spans.is_none() && row.right.spans.is_none())
    );
    assert_eq!(
        shown.notices,
        ["The words that changed are marked in the first 16 rows only."]
    );
}

#[test]
fn a_diff_with_runs_to_spare_marks_every_row_and_says_nothing() {
    let shown = diff("a b c\n", "a x c\n").unwrap();
    assert!(shown.rows[0].left.spans.is_some() && shown.rows[0].right.spans.is_some());
    assert_eq!(shown.notices, NONE);
}
