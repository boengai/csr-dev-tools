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
