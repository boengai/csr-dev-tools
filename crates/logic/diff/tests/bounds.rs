//! What `compare` does with untrusted text: two big or two very different
//! texts are answered in a bound, and not waited for (`main` has no bound: its
//! search keeps a table of every diagonal of every round, and two thousand
//! lines each way, all different, take it to a gigabyte).

use logic_diff::{
    Kind, MAX_BYTES, MAX_LINES, MAX_MARKED_BYTES, MAX_ROWS, SpanKind, TooLarge, compare,
    create_unified_diff, diff_lines, diff_words,
};

fn numbered(prefix: &str, count: usize) -> String {
    (0..count).fold(String::new(), |text, i| text + &format!("{prefix}{i}\n"))
}

#[test]
fn texts_that_share_nothing_get_the_coarse_diff() {
    // 20,000 lines each way and not one in common: the shortest diff is 40,000
    // edits and a table of 40,000 rounds, which the budget stops at about 4,000.
    let (old, new) = (numbered("old ", 20_000), numbered("new ", 20_000));
    let compared = compare(&old, &new).unwrap();
    assert!(!compared.minimal);
    assert_eq!(compared.total_rows, 20_000);
    assert_eq!(compared.rows.len(), MAX_ROWS);
    assert_eq!(compared.rows[0].left.text, "old 0");
    assert_eq!(compared.rows[0].right.text, "new 0");
    assert!(
        compared
            .unified
            .starts_with("--- text\n+++ text\n@@ -1,20000 +1,20000 @@\n-old 0\n")
    );
    // The hunk is all the old lines, then all the new.
    assert_eq!(compared.unified.matches("\n-old ").count(), 20_000);
    assert_eq!(compared.unified.matches("\n+new ").count(), 20_000);
}

#[test]
fn the_coarse_diff_keeps_what_the_texts_start_and_end_with_in_common() {
    let old = format!("head\n{}tail\n", numbered("old ", 5_000));
    let new = format!("head\n{}tail\n", numbered("new ", 5_000));
    let changes = diff_lines(&old, &new);
    assert_eq!(changes.len(), 4);
    assert_eq!((changes[0].added, changes[0].removed), (false, false));
    assert_eq!(changes[0].value, "head\n");
    assert!(changes[1].removed && changes[2].added);
    assert_eq!(changes[3].value, "tail\n");
    let unified = create_unified_diff(&old, &new, 3);
    // The head, the changed lines and the tail are one hunk of 5,002 lines.
    assert!(unified.contains("@@ -1,5002 +1,5002 @@\n head\n-old 0\n"));
    assert!(unified.ends_with("+new 4999\n tail\n"));
}

#[test]
fn a_few_changes_in_a_huge_text_are_still_the_shortest_diff() {
    // 100,000 lines with ten changed: D is 20, so far inside the budget.
    let old = numbered("line ", 100_000);
    let new = old
        .replace("line 5000\n", "five thousand\n")
        .replace("line 90000\n", "ninety thousand\n");
    let compared = compare(&old, &new).unwrap();
    assert!(compared.minimal);
    assert_eq!(compared.total_rows, 100_000);
    assert_eq!(compared.rows.len(), MAX_ROWS);
    assert_eq!(compared.unified.matches("\n-").count(), 2);
    assert!(compared.unified.contains("-line 90000\n+ninety thousand\n"));
}

#[test]
fn identical_huge_texts_are_all_unchanged() {
    let text = numbered("line ", 120_000);
    let compared = compare(&text, &text).unwrap();
    assert!(compared.minimal);
    assert_eq!(compared.total_rows, 120_000);
    assert_eq!(compared.unified, "--- text\n+++ text\n");
}

#[test]
fn long_lines_of_one_length_that_differ_late_cost_their_length() {
    // 200 lines of 20,000 bytes, equal but for the last byte: each comparison
    // reads a line to its end, which is what the budget is charged for.
    let line = |tag: char| "x".repeat(19_999) + &tag.to_string();
    let old: String = (0..200).map(|_| line('a') + "\n").collect();
    let new: String = (0..200).map(|_| line('b') + "\n").collect();
    let compared = compare(&old, &new).unwrap();
    assert!(!compared.minimal);
    assert_eq!(compared.total_rows, 200);
    assert_eq!(compared.rows[0].left.kind, Kind::Removed);
}

/// Whether any word of the line is marked as not equal.
fn marked(cell: &logic_diff::Cell) -> bool {
    cell.spans
        .as_ref()
        .is_some_and(|spans| spans.iter().any(|span| span.kind != SpanKind::Equal))
}

/// Whether any word of the line is marked as equal.
fn matched(cell: &logic_diff::Cell) -> bool {
    cell.spans
        .as_ref()
        .is_some_and(|spans| spans.iter().any(|span| span.kind == SpanKind::Equal))
}

#[test]
fn a_pair_of_long_lines_is_marked_from_their_common_head_and_tail() {
    // One line each, 14,000 words, a word differing in the middle: the words
    // diff is the shortest, since the budget is plenty for one change.
    let words = |middle: &str| format!("{}{middle} {}", "w ".repeat(7_000), "z ".repeat(7_000));
    let compared = compare(&format!("{}\n", words("a")), &format!("{}\n", words("b"))).unwrap();
    let spans = compared.rows[0].left.spans.as_ref().unwrap();
    assert_eq!(
        spans
            .iter()
            .filter(|span| span.kind != SpanKind::Equal)
            .count(),
        1
    );
}

#[test]
fn a_pair_of_lines_past_the_limit_is_drawn_with_no_words_marked() {
    // Two lines of one word each: the pair is marked up to the limit, in bytes
    // of both lines together, and not a byte past it.
    let pair = |bytes: usize| {
        let (old, new) = ("a".repeat(bytes / 2), "b".repeat(bytes - bytes / 2));
        compare(&format!("{old}\n"), &format!("{new}\n"))
            .unwrap()
            .rows
    };
    let at = pair(MAX_MARKED_BYTES);
    assert!(marked(&at[0].left) && marked(&at[0].right));
    let past = pair(MAX_MARKED_BYTES + 1);
    assert_eq!(past.len(), 1);
    assert_eq!(past[0].left.spans, None);
    assert_eq!(past[0].right.spans, None);
    assert_eq!(past[0].left.kind, Kind::Removed);
    assert_eq!(past[0].right.kind, Kind::Added);
    assert_eq!(
        past[0].left.text.len() + past[0].right.text.len(),
        MAX_MARKED_BYTES + 1
    );
}

#[test]
fn many_pairs_of_lines_share_one_budget_for_their_words() {
    // 1,000 pairs, each of 100 words that all differ: separately each pair is
    // a search of 200 edits that finds the spaces they share, together they
    // are over the budget. The first pairs have those spaces marked as equal;
    // once the budget is spent the pairs that follow are drawn as one change.
    let word_line = |tag: &str, i: usize| {
        (0..100)
            .map(|w| format!("{tag}{i}_{w}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let old: String = (0..1_000).map(|i| word_line("o", i) + "\n").collect();
    let new: String = (0..1_000).map(|i| word_line("n", i) + "\n").collect();
    let compared = compare(&old, &new).unwrap();
    assert_eq!(compared.rows.len(), 1_000);
    assert!(matched(&compared.rows[0].left), "the first pair is exact");
    assert!(
        !matched(&compared.rows[999].left),
        "the last pair has nothing left to search with"
    );
    for row in &compared.rows {
        let joined = |cell: &logic_diff::Cell| -> String {
            cell.spans
                .as_ref()
                .unwrap()
                .iter()
                .map(|span| span.text.as_str())
                .collect()
        };
        assert_eq!(joined(&row.left), row.left.text);
        assert_eq!(joined(&row.right), row.right.text);
    }
}

/// Long lines that differ at their start are told apart at their start: a
/// change in a text of wide lines is as cheap to find as in one of narrow lines.
#[test]
fn long_lines_that_differ_from_the_start_are_cheap_to_tell_apart() {
    // 1,000 lines of 2,048 bytes, each led by an id as wide as the next. 550
    // lines of another text go in front, and the last line changes: 552 edits,
    // which is 150,000 diagonals, each of them comparing lines of one length.
    let line = |tag: char, i: usize| format!("{tag}{i:05} {}\n", "a ".repeat(1_020));
    let body: String = (0..999).map(|i| line('u', i)).collect();
    let old = format!("{body}{}", line('o', 0));
    let new = format!(
        "{}{body}{}",
        (0..550).map(|i| line('p', i)).collect::<String>(),
        line('n', 0)
    );
    let compared = compare(&old, &new).unwrap();
    assert!(compared.minimal);
    assert_eq!(compared.total_rows, 1_000 + 550);
    // Only the last line has a partner, so only it has words marked.
    let paired = compared
        .rows
        .iter()
        .filter(|row| row.left.spans.is_some())
        .count();
    assert_eq!(paired, 1);
}

#[test]
fn text_of_newlines_is_refused_before_its_lines_are_taken() {
    // 4 MiB of nothing but newlines on each side: 8 million lines.
    let newlines = "\n".repeat(MAX_BYTES / 2);
    assert_eq!(compare(&newlines, &newlines).unwrap_err(), TooLarge::Lines);
    // The limit is in lines, both texts together, and counts a last line with
    // no newline.
    let at = numbered("", MAX_LINES / 2);
    assert!(compare(&at, &at).is_ok());
    assert_eq!(
        compare(&at, &format!("{at}x")).unwrap_err(),
        TooLarge::Lines
    );
}

#[test]
fn rows_are_kept_up_to_the_limit_and_counted_past_it() {
    let at = numbered("l", MAX_ROWS);
    let compared = compare(&at, &at).unwrap();
    assert_eq!(
        (compared.rows.len(), compared.total_rows),
        (MAX_ROWS, MAX_ROWS)
    );
    let past = numbered("l", MAX_ROWS + 1);
    let compared = compare(&past, &past).unwrap();
    assert_eq!(
        (compared.rows.len(), compared.total_rows),
        (MAX_ROWS, MAX_ROWS + 1)
    );
    // The line numbers go on past the last row that is kept.
    assert_eq!(compared.rows[MAX_ROWS - 1].left.number, Some(MAX_ROWS));
}

#[test]
fn rows_past_the_limit_count_pairs_and_stand_alones_alike() {
    // 3,000 unchanged, then `a` beside `x`, `b` alone, `m`, and `y` and `z` alone.
    let head = numbered("l", MAX_ROWS);
    let compared = compare(&format!("{head}a\nb\nm\n"), &format!("{head}x\nm\ny\nz\n")).unwrap();
    assert_eq!(compared.rows.len(), MAX_ROWS);
    assert_eq!(compared.total_rows, MAX_ROWS + 5);
}

#[test]
fn text_over_the_byte_limit_is_refused() {
    let half = "a".repeat(MAX_BYTES / 2);
    assert!(compare(&half, &half).is_ok());
    assert_eq!(compare(&half, &(half.clone() + "a")), Err(TooLarge::Bytes));
    assert_eq!(
        compare(&"a".repeat(MAX_BYTES + 1), ""),
        Err(TooLarge::Bytes)
    );
    assert_eq!(
        compare("", &"a".repeat(MAX_BYTES + 1)),
        Err(TooLarge::Bytes)
    );
}

#[test]
fn text_over_the_line_limit_is_refused() {
    let half = "\n".repeat(MAX_LINES / 2);
    assert!(compare(&half, &half).is_ok());
    assert_eq!(compare(&half, &(half.clone() + "\n")), Err(TooLarge::Lines));
    assert_eq!(
        compare(&"\n".repeat(MAX_LINES + 1), ""),
        Err(TooLarge::Lines)
    );
}

#[test]
fn a_word_diff_of_a_huge_line_is_bounded_too() {
    let old = "a ".repeat(400_000);
    let new = "b ".repeat(400_000);
    let changes = diff_words(&old, &new);
    assert!(changes.iter().any(|change| change.removed));
    assert!(changes.iter().any(|change| change.added));
}
