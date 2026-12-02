//! Every pair of texts of up to four lines over `a`, `b` and `c`: the changes
//! rebuild both texts with as few edited lines as possible, and the unified
//! diff patches the old text into the new one.

use logic_diff::{create_unified_diff, diff_lines};

fn texts() -> Vec<Vec<&'static str>> {
    let mut texts = vec![Vec::new()];
    let mut longest = texts.clone();
    for _ in 0..4 {
        longest = longest
            .iter()
            .flat_map(|text| ["a\n", "b\n", "c\n"].map(|line| [&text[..], &[line]].concat()))
            .collect();
        texts.extend(longest.clone());
    }
    texts
}

/// The length of the longest common subsequence.
fn common_lines(old: &[&str], new: &[&str]) -> usize {
    let mut row = vec![0; new.len() + 1];
    for old_line in old {
        let mut diagonal = 0;
        for (j, new_line) in new.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if old_line == new_line {
                diagonal + 1
            } else {
                above.max(row[j])
            };
            diagonal = above;
        }
    }
    row[new.len()]
}

#[test]
fn changes_rebuild_both_texts_with_the_fewest_edits() {
    for old in &texts() {
        for new in &texts() {
            let (old_text, new_text) = (old.concat(), new.concat());
            let changes = diff_lines(&old_text, &new_text);
            let side = |skip_added: bool| -> String {
                changes
                    .iter()
                    .filter(|c| if skip_added { !c.added } else { !c.removed })
                    .map(|c| c.value.as_str())
                    .collect()
            };
            assert_eq!(side(true), old_text, "{old:?} {new:?}");
            assert_eq!(side(false), new_text, "{old:?} {new:?}");
            let edited: usize = changes
                .iter()
                .filter(|c| c.added || c.removed)
                .map(|c| c.value.lines().count())
                .sum();
            assert_eq!(
                edited,
                old.len() + new.len() - 2 * common_lines(old, new),
                "{old:?} {new:?}"
            );
            for pair in changes.windows(2) {
                assert_ne!(
                    (pair[0].added, pair[0].removed),
                    (pair[1].added, pair[1].removed),
                    "unmerged runs: {old:?} {new:?}"
                );
            }
        }
    }
}

fn number(text: &str) -> usize {
    match text.parse() {
        Ok(number) => number,
        Err(error) => unreachable!("{text:?}: {error}"),
    }
}

/// One side of a header: `"3,2"` is `(3, 2)`, `"3"` is `(3, 1)`, and `"2,0"`,
/// an empty range that names the line before it, is `(3, 0)`.
fn range(text: &str) -> (usize, usize) {
    let (start, count) = match text.split_once(',') {
        Some((start, count)) => (number(start), number(count)),
        None => (number(text), 1),
    };
    if count == 0 {
        (start + 1, 0)
    } else {
        (start, count)
    }
}

/// `"@@ -3 +4,0 @@"` as `[3, 1, 5, 0]`.
fn header(line: &str) -> [usize; 4] {
    let sides = line
        .strip_prefix("@@ -")
        .and_then(|rest| rest.strip_suffix(" @@"))
        .and_then(|sides| sides.split_once(" +"));
    let Some((old, new)) = sides else {
        unreachable!("bad hunk header {line:?}")
    };
    let ((old_start, old_count), (new_start, new_count)) = (range(old), range(new));
    [old_start, old_count, new_start, new_count]
}

/// Applies the diff to `old`, checking every line number, count and context
/// line on the way.
fn patch(old: &[&str], diff: &str) -> String {
    let mut patched: Vec<&str> = Vec::new();
    let mut read = 0;
    let mut left = (0, 0);
    for line in diff.split_inclusive('\n').skip(2) {
        if line.starts_with("@@") {
            assert_eq!(left, (0, 0), "short hunk in {diff:?}");
            let [old_start, old_count, new_start, new_count] = header(line.trim_end());
            let skipped = &old[read..old_start - 1];
            patched.extend(skipped);
            read += skipped.len();
            assert_eq!(new_start, patched.len() + 1, "{diff:?}");
            left = (old_count, new_count);
            continue;
        }
        let (mark, content) = line.split_at(1);
        if mark != "+" {
            assert_eq!(old[read], content, "{diff:?}");
            read += 1;
            left.0 -= 1;
        }
        if mark != "-" {
            patched.push(content);
            left.1 -= 1;
        }
    }
    assert_eq!(left, (0, 0), "short hunk in {diff:?}");
    patched.extend(&old[read..]);
    patched.concat()
}

#[test]
fn the_unified_diff_patches_old_into_new() {
    for old in &texts() {
        for new in &texts() {
            for context in 0..3 {
                let diff = create_unified_diff(&old.concat(), &new.concat(), context);
                assert_eq!(patch(old, &diff), new.concat(), "{diff:?}");
            }
        }
    }
}
