//! Every case in `main`'s `src/utils/text-sort.spec.ts`, with its input and its
//! answer, and the edges of the lines, the orders and the numbers.

use super::*;

/// `localeCompare` for text where it agrees with the code points: lower-case
/// ASCII. The differential test (`tests/javascript.rs`) holds the comparison
/// to the browser's.
fn locale(a: &str, b: &str) -> Ordering {
    a.cmp(b)
}

const DEFAULT: SortOptions = SortOptions {
    remove_duplicates: false,
    remove_empty: false,
    sort_mode: SortMode::Az,
    trim_lines: false,
};

fn output(text: &str, options: SortOptions) -> String {
    sort_and_process_text(text, options, locale).output
}

fn with_mode(sort_mode: SortMode) -> SortOptions {
    SortOptions {
        sort_mode,
        ..DEFAULT
    }
}

#[test]
fn sorts_a_to_z() {
    assert_eq!(
        output("cherry\napple\nbanana", DEFAULT),
        "apple\nbanana\ncherry"
    );
}

#[test]
fn sorts_z_to_a() {
    assert_eq!(
        output("cherry\napple\nbanana", with_mode(SortMode::Za)),
        "cherry\nbanana\napple"
    );
}

#[test]
fn sorts_by_length_ascending() {
    assert_eq!(
        output("bb\naaa\nc", with_mode(SortMode::LengthAsc)),
        "c\nbb\naaa"
    );
}

#[test]
fn sorts_by_length_descending() {
    assert_eq!(
        output("bb\naaa\nc", with_mode(SortMode::LengthDesc)),
        "aaa\nbb\nc"
    );
}

#[test]
fn sorts_numerically() {
    assert_eq!(
        output("10\n2\n1\n20", with_mode(SortMode::Numeric)),
        "1\n2\n10\n20"
    );
}

#[test]
fn removes_duplicates() {
    let options = SortOptions {
        remove_duplicates: true,
        ..DEFAULT
    };
    assert_eq!(output("a\nb\na\nc\nb", options), "a\nb\nc");
}

#[test]
fn removes_empty_lines() {
    let options = SortOptions {
        remove_empty: true,
        ..DEFAULT
    };
    assert_eq!(output("a\n\nb\n\nc", options), "a\nb\nc");
}

#[test]
fn trims_whitespace() {
    let options = SortOptions {
        trim_lines: true,
        ..DEFAULT
    };
    assert_eq!(output("  a  \n  b  ", options), "a\nb");
}

#[test]
fn returns_line_counts() {
    let options = SortOptions {
        remove_duplicates: true,
        remove_empty: true,
        ..DEFAULT
    };
    let sorted = sort_and_process_text("a\nb\na\n\nc", options, locale);
    assert_eq!(sorted.line_count_before, 5);
    assert_eq!(sorted.line_count_after, 3);
}

#[test]
fn handles_numeric_sort_with_non_numeric_lines() {
    assert_eq!(
        output("10\nhello\n2\nworld", with_mode(SortMode::Numeric)),
        "2\n10\nhello\nworld"
    );
}

#[test]
fn a_text_with_no_lines_is_one_empty_line() {
    let sorted = sort_and_process_text("", DEFAULT, locale);
    assert_eq!(
        sorted,
        Sorted {
            line_count_after: 1,
            line_count_before: 1,
            output: String::new()
        }
    );
}

/// `\r\n` is one line break, and a lone `\r` stays in its line.
#[test]
fn a_carriage_return_and_line_feed_break_one_line() {
    let sorted = sort_and_process_text("b\r\na\r\nc", DEFAULT, locale);
    assert_eq!(sorted.output, "a\nb\nc");
    assert_eq!(sorted.line_count_before, 3);
    assert_eq!(output("b\ra\nc", DEFAULT), "b\ra\nc");
}

#[test]
fn lines_keep_their_spaces_unless_trimmed() {
    assert_eq!(output(" b\na ", DEFAULT), " b\na ");
}

/// The whitespace of `trim` and of the empty check is JavaScript's: U+FEFF is
/// whitespace, and U+0085 is not.
#[test]
fn whitespace_is_what_javascript_trims() {
    let trimmed = SortOptions {
        trim_lines: true,
        ..DEFAULT
    };
    assert_eq!(
        output("\u{feff}a\u{a0}\n\u{2028}b\u{3000}", trimmed),
        "a\nb"
    );
    assert_eq!(output("\u{85}a\u{85}", trimmed), "\u{85}a\u{85}");
    let no_empty = SortOptions {
        remove_empty: true,
        ..DEFAULT
    };
    assert_eq!(output("\u{feff}\n \t\na\n\u{85}", no_empty), "a\n\u{85}");
}

/// Trimming comes first, so lines that differ only in their ends are
/// duplicates, and a line of whitespace is empty after it as before.
#[test]
fn lines_are_trimmed_before_they_are_dropped() {
    let options = SortOptions {
        remove_duplicates: true,
        remove_empty: true,
        trim_lines: true,
        ..DEFAULT
    };
    let sorted = sort_and_process_text(" a\na \n   \n\nb", options, locale);
    assert_eq!(sorted.output, "a\nb");
    assert_eq!(sorted.line_count_before, 5);
    assert_eq!(sorted.line_count_after, 2);
}

/// Blank lines that are not dropped are duplicates of each other.
#[test]
fn duplicates_are_compared_as_they_are() {
    let options = SortOptions {
        remove_duplicates: true,
        ..DEFAULT
    };
    assert_eq!(output("a\nA\n a\na\n \n \n\n", options), "\n \n a\nA\na");
    assert_eq!(output("a\n\n\nb", options), "\na\nb");
}

/// The first of equal lines is the one kept: the order is that of first
/// appearance, whatever the sort then does.
#[test]
fn a_duplicate_is_dropped_before_the_sort() {
    let options = SortOptions {
        remove_duplicates: true,
        sort_mode: SortMode::LengthAsc,
        ..DEFAULT
    };
    assert_eq!(output("bb\na\nbb\nc", options), "a\nc\nbb");
}

/// A length is UTF-16 code units: a letter outside the Basic Multilingual
/// Plane is two.
#[test]
fn length_counts_utf16_code_units() {
    assert_eq!(length("😀"), 2);
    assert_eq!(
        output("😀\nab\nabc", with_mode(SortMode::LengthAsc)),
        "😀\nab\nabc"
    );
    assert_eq!(
        output("ab\n😀\nabc", with_mode(SortMode::LengthAsc)),
        "ab\n😀\nabc"
    );
    assert_eq!(output("é\n😀", with_mode(SortMode::LengthAsc)), "é\n😀");
    assert_eq!(
        output("é\n😀\nab", with_mode(SortMode::LengthDesc)),
        "😀\nab\né"
    );
}

/// The sorts are stable: lines the order calls equal keep their order.
#[test]
fn equal_lines_keep_the_order_they_had() {
    assert_eq!(
        output("bb\naa\nc\ndd", with_mode(SortMode::LengthAsc)),
        "c\nbb\naa\ndd"
    );
    assert_eq!(
        output("bb\naa\nc\ndd", with_mode(SortMode::LengthDesc)),
        "bb\naa\ndd\nc"
    );
    assert_eq!(
        output("1\n1.0\n01\n1e0", with_mode(SortMode::Numeric)),
        "1\n1.0\n01\n1e0"
    );
}

#[test]
fn counts_lines_as_the_tool_shows_them() {
    assert_eq!(count_lines(""), 1);
    assert_eq!(count_lines("a"), 1);
    assert_eq!(count_lines("a\nb"), 2);
    assert_eq!(count_lines("a\r\nb\r\n"), 3);
    assert_eq!(count_lines("a\rb"), 1);
    assert_eq!(count_lines("\n\n"), 3);
}

#[test]
fn a_sort_mode_is_known_by_its_key() {
    for mode in SortMode::ALL {
        assert_eq!(SortMode::from_key(mode.key()), Some(mode));
    }
    let keys = SortMode::ALL.map(SortMode::key);
    assert_eq!(keys, ["az", "za", "length-asc", "length-desc", "numeric"]);
    assert_eq!(SortMode::from_key("zzz"), None);
    assert_eq!(SortMode::from_key(""), None);
    assert_eq!(SortMode::from_key("AZ"), None);
}

#[test]
fn the_sort_modes_are_the_strings_the_tool_saves() {
    for (mode, saved) in [
        (SortMode::Az, "\"az\""),
        (SortMode::Za, "\"za\""),
        (SortMode::LengthAsc, "\"length-asc\""),
        (SortMode::LengthDesc, "\"length-desc\""),
        (SortMode::Numeric, "\"numeric\""),
    ] {
        assert_eq!(serde_json::to_string(&mode).unwrap(), saved);
        assert_eq!(serde_json::from_str::<SortMode>(saved).unwrap(), mode);
    }
    assert!(serde_json::from_str::<SortMode>("\"zzz\"").is_err());
    assert_eq!(SortMode::default(), SortMode::Az);
}

mod float;
mod order;
