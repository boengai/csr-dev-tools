//! What `main` loses on a `.env` round trip, kept here (#747): a quoted value
//! that spans lines, a key with `=`, a backslash or quote, and the escapes of a
//! double-quoted value.

use super::*;

fn parsed(input: &str) -> Parsed {
    parse_env(input).unwrap()
}

fn one(input: &str) -> String {
    let entries = parsed(input).entries;
    assert_eq!(entries.len(), 1, "{input:?}");
    entries[0].1.clone()
}

#[test]
fn a_double_quoted_value_may_span_lines() {
    assert_eq!(one("A=\"line1\nline2\n  line3\""), "line1\nline2\n  line3");
    assert_eq!(
        parsed("A=\"x\ny\"\nB=2").entries,
        pairs(&[("A", "x\ny"), ("B", "2")])
    );
}

#[test]
fn the_lines_of_a_quoted_value_are_not_read_as_lines() {
    let result = parsed("A=\"# not a comment\nB=not a key\n\nnot a warning\"\nC=3");
    assert_eq!(
        result.entries,
        pairs(&[
            ("A", "# not a comment\nB=not a key\n\nnot a warning"),
            ("C", "3")
        ])
    );
    assert_eq!(result.warnings, Vec::<String>::new());
}

#[test]
fn a_single_quoted_value_may_span_lines_and_is_literal() {
    assert_eq!(one("A='a\\nb\nc\\\"d'"), "a\\nb\nc\\\"d");
}

#[test]
fn the_space_inside_the_quotes_is_kept_on_every_line() {
    assert_eq!(one("A=\"  x  \n  y  \""), "  x  \n  y  ");
}

#[test]
fn a_line_break_inside_quotes_is_one_line_feed_whatever_the_file_uses() {
    assert_eq!(
        parsed("A=\"x\r\ny\"\r\nB=1").entries,
        pairs(&[("A", "x\ny"), ("B", "1")])
    );
}

#[test]
fn the_warnings_name_the_line_the_entry_starts_on() {
    let result = parsed("A=\"x\ny\"\nnonsense\n=z");
    assert_eq!(
        result.warnings,
        ["Line 3: malformed (no = sign)", "Line 4: empty key"]
    );
}

#[test]
fn a_value_that_never_closes_is_read_a_line_at_a_time_as_main_does() {
    let result = parsed("A=\"x\nB=1\nC=2");
    assert_eq!(
        result.entries,
        pairs(&[("A", "\"x"), ("B", "1"), ("C", "2")])
    );
    assert_eq!(
        parsed("A='x\nB=1").entries,
        pairs(&[("A", "'x"), ("B", "1")])
    );
}

#[test]
fn a_closing_quote_with_text_after_it_is_not_a_closing_quote() {
    let result = parsed("A=\"x\ny\" tail\nB=1");
    assert_eq!(result.entries, pairs(&[("A", "\"x"), ("B", "1")]));
    assert_eq!(result.warnings, ["Line 2: malformed (no = sign)"]);
}

#[test]
fn an_empty_key_does_not_take_the_lines_after_it() {
    let result = parsed("=\"x\ny\"\nB=1");
    assert_eq!(result.entries, pairs(&[("B", "1")]));
    assert_eq!(
        result.warnings,
        ["Line 1: empty key", "Line 2: malformed (no = sign)"]
    );
}

#[test]
fn a_double_quoted_value_has_the_escapes_dotenv_has() {
    assert_eq!(one("A=\"a\\nb\\rc\""), "a\nb\rc");
    assert_eq!(one("A=\"say \\\"hi\\\"\""), "say \"hi\"");
    assert_eq!(one("A=\"C:\\\\dir\""), "C:\\dir");
    // Any other backslash stays as it was written.
    assert_eq!(one("A=\"a\\tb\\x\\\\\""), "a\\tb\\x\\");
    assert_eq!(one("A=\"end\\\\\""), "end\\");
}

#[test]
fn a_backslash_at_the_end_of_a_line_is_a_backslash() {
    assert_eq!(one("A=\"a\\\nb\""), "a\\\nb");
}

#[test]
fn a_value_that_is_not_quoted_keeps_its_backslashes() {
    assert_eq!(one("A=C:\\dir\\new"), "C:\\dir\\new");
    assert_eq!(one("A='C:\\dir\\new'"), "C:\\dir\\new");
}

#[test]
fn a_quoted_key_may_hold_an_equals_sign() {
    assert_eq!(
        parsed("\"a=b\"=c\n'x=y' = z\n\"q\\\"r\"=1").entries,
        pairs(&[("a=b", "c"), ("x=y", "z"), ("q\"r", "1")])
    );
}

#[test]
fn a_quoted_key_is_not_trimmed_and_may_be_a_space() {
    assert_eq!(
        parsed("\" a \"=1\n\" \"=2").entries,
        pairs(&[(" a ", "1"), (" ", "2")])
    );
}

#[test]
fn a_quoted_key_has_the_escapes_of_a_double_quoted_value() {
    assert_eq!(
        parsed("\"a\\nb\"=1\n'a\\nb'=2").entries,
        pairs(&[("a\nb", "1"), ("a\\nb", "2")])
    );
}

#[test]
fn a_quoted_key_with_a_multi_line_value() {
    assert_eq!(
        parsed("\"k=1\"=\"x\ny\"").entries,
        pairs(&[("k=1", "x\ny")])
    );
}

#[test]
fn a_quote_that_is_not_a_key_is_read_as_main_reads_it() {
    assert_eq!(
        parsed("\"a\"b=c\n\"a=b\n'x'\n\"\"=z").entries,
        pairs(&[("\"a\"b", "c"), ("\"a", "b")])
    );
}

#[test]
fn an_unclosed_quote_in_every_line_is_read_in_linear_time() {
    let source = "A=\"x\n".repeat(5_000);
    let result = parsed(&source);
    assert_eq!(result.entries.len(), 5_000);
}

#[test]
fn a_nasty_value_survives_a_round_trip() {
    for value in [
        "a\\b",
        "a\\\\b",
        "a\"b",
        "\\\"",
        "a\nb",
        "a\r\nb",
        "line1\nline2\n",
        "  padded  ",
        "x=y # z",
        "'quoted'",
        "\"quoted\"",
        "end\\",
        "\\n",
        "a\tb",
        "",
        "日本\nlanguage",
        "\n",
        "\"\n\"",
    ] {
        let json = serde_json::json!({ "A": value, "B": "next" }).to_string();
        let env = json_to_env(&json).unwrap();
        assert_eq!(
            parsed(&env).entries,
            pairs(&[("A", value), ("B", "next")]),
            "{value:?} through {env:?}"
        );
    }
}

#[test]
fn a_nasty_key_survives_a_round_trip() {
    for key in [
        "a=b", "=", "a==", "a b", " lead", "trail ", "#c", "\"q", "'q", "a\nb", "a\\b", "a\"b=c\"",
        "x\ty", "a#b", "export A",
    ] {
        let json = serde_json::json!({ key: "v", "Z": "w" }).to_string();
        let env = json_to_env(&json).unwrap();
        let entries = parsed(&env).entries;
        assert_eq!(
            entries,
            pairs(&[(key, "v"), ("Z", "w")]),
            "{key:?} through {env:?}"
        );
    }
}

#[test]
fn json_env_json_is_the_same_object() {
    let source = "A=\"a\\\\b\"\nB=\"x\\ny\"\nC='lit\\eral'\nD=\"\\\"q\\\"\"\n\"k=1\"=v";
    let json = env_to_compact_json(source).unwrap().text;
    let env = json_to_env(&json).unwrap();
    assert_eq!(env_to_compact_json(&env).unwrap().text, json);
}
