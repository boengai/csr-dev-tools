//! Reading a `.env` source.

use super::*;

fn parsed(input: &str) -> Parsed {
    parse_env(input).unwrap()
}

#[test]
fn a_blank_source_is_refused() {
    for blank in ["", "   ", "\n\n", " \t\r\n", "\u{feff}", "\u{a0}\u{2028}"] {
        assert_eq!(parse_env(blank), Err("Empty input".to_owned()), "{blank:?}");
    }
}

#[test]
fn a_source_with_only_comments_has_no_entry_and_no_warning() {
    let result = parsed("# a\n  # b\n\n#c=d");
    assert_eq!(result.entries, []);
    assert_eq!(result.warnings, Vec::<String>::new());
}

#[test]
fn a_line_is_a_key_and_a_value() {
    assert_eq!(
        parsed("FOO=bar\nBAZ=123").entries,
        pairs(&[("FOO", "bar"), ("BAZ", "123")])
    );
}

#[test]
fn the_key_and_the_value_are_trimmed() {
    assert_eq!(
        parsed("  FOO \t=\t bar  \r\n\u{feff}A=\u{a0}b\u{3000}").entries,
        pairs(&[("FOO", "bar"), ("A", "b")])
    );
}

/// JavaScript's `trim` leaves U+0085 alone, and takes U+FEFF.
#[test]
fn only_what_javascript_trims_is_trimmed() {
    assert_eq!(
        parsed("A=\u{85}b\u{85}").entries,
        pairs(&[("A", "\u{85}b\u{85}")])
    );
    assert_eq!(parsed("\u{85}A=b").entries, pairs(&[("\u{85}A", "b")]));
}

#[test]
fn the_first_equals_sign_splits_the_line() {
    assert_eq!(
        parsed("URL=postgres://h/db?a=b=c\nB==\nC=x=").entries,
        pairs(&[("URL", "postgres://h/db?a=b=c"), ("B", "="), ("C", "x=")])
    );
}

#[test]
fn an_empty_value_is_kept() {
    assert_eq!(
        parsed("A=\nB=  \nC=\"\"").entries,
        pairs(&[("A", ""), ("B", ""), ("C", "")])
    );
}

#[test]
fn a_pair_of_matching_quotes_is_taken_off_the_value() {
    assert_eq!(
        parsed("A=\"x y\"\nB='x y'\nC=\" padded \"\nD=\"a\"b\"\nE=\"\"\"").entries,
        pairs(&[
            ("A", "x y"),
            ("B", "x y"),
            ("C", " padded "),
            ("D", "a\"b"),
            ("E", "\"")
        ])
    );
}

#[test]
fn quotes_that_do_not_match_stay() {
    assert_eq!(
        parsed("A=\"x'\n\nB='x\"\n\nC=\"x\n\nD=x\"\nE=`x`\nF=\"x\" # c").entries,
        pairs(&[
            ("A", "x'\n\nB='x"),
            ("C", "x\n\nD=x"),
            ("E", "`x`"),
            ("F", "\"x\" # c")
        ])
    );
    assert_eq!(
        parsed("A=\"x'\nB='x\"").entries,
        pairs(&[("A", "x'\nB='x")])
    );
    // Each quote closes at the next one of its own kind, so this is one value.
    assert_eq!(
        parsed("A=\"x'\nB='x\nD=x\"").entries,
        pairs(&[("A", "x'\nB='x\nD=x")])
    );
}

/// A single quote starts and ends the value, so nothing is left.
#[test]
fn a_lone_quote_leaves_an_empty_value() {
    assert_eq!(parsed("A=\"\nB='").entries, pairs(&[("A", ""), ("B", "")]));
}

#[test]
fn an_escape_a_comment_and_an_export_are_part_of_the_text() {
    assert_eq!(
        parsed("A=\"a\\nb\"\nB=x # c\nexport C=1").entries,
        pairs(&[("A", "a\nb"), ("B", "x # c"), ("export C", "1")])
    );
}

#[test]
fn a_line_with_no_equals_sign_is_a_warning_that_names_its_line() {
    let result = parsed("A=1\n\nnonsense\n  \n  also bad");
    assert_eq!(result.entries, pairs(&[("A", "1")]));
    assert_eq!(
        result.warnings,
        [
            "Line 3: malformed (no = sign)",
            "Line 5: malformed (no = sign)"
        ]
    );
}

#[test]
fn an_empty_key_is_a_warning_that_names_its_line() {
    let result = parsed("=x\nA=1\n  =y\n\" \"=z");
    assert_eq!(result.entries, pairs(&[("A", "1"), (" ", "z")]));
    assert_eq!(result.warnings, ["Line 1: empty key", "Line 3: empty key"]);
}

#[test]
fn a_line_that_starts_with_a_hash_after_trimming_is_a_comment() {
    assert_eq!(parsed("  #A=1\n#\nB=2").entries, pairs(&[("B", "2")]));
}

#[test]
fn a_repeated_key_is_two_entries() {
    assert_eq!(parsed("A=1\nA=2").entries, pairs(&[("A", "1"), ("A", "2")]));
}

#[test]
fn lines_are_split_at_line_feeds_only() {
    let result = parsed("A=1\rB=2\nC=3");
    assert_eq!(result.entries, pairs(&[("A", "1\rB=2"), ("C", "3")]));
}
