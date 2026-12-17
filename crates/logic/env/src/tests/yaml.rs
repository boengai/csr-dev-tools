//! A `.env` source as YAML, which reads back as the strings it was given.

use super::*;

fn yaml(source: &str) -> String {
    env_to_yaml(source).unwrap().text
}

#[test]
fn a_plain_value_is_written_as_it_is() {
    assert_eq!(yaml("A=hello\nB=two words"), "A: hello\nB: two words\n");
}

#[test]
fn the_warnings_come_with_the_yaml() {
    let converted = env_to_yaml("A=1\nnonsense").unwrap();
    assert_eq!(converted.warnings, ["Line 2: malformed (no = sign)"]);
    assert_eq!(env_to_yaml("# only").unwrap().text, "{}\n");
    assert_eq!(env_to_yaml(" ").unwrap_err(), "Empty input");
}

#[test]
fn what_main_quoted_stays_quoted() {
    assert_eq!(
        yaml("A=\nB=true\nC=null\nD=~\nE=12\nF=1.5e3\nG=a: b\nH=# c\nI=x\\ny"),
        "A: \"\"\nB: \"true\"\nC: \"null\"\nD: \"~\"\nE: \"12\"\nF: \"1.5e3\"\nG: \"a: b\"\nH: \"# c\"\nI: x\\ny\n"
    );
}

/// `[1,2]` is a list, `{a: 1}` a mapping, `yes` a boolean to YAML 1.1.
#[test]
fn a_value_that_yaml_reads_as_another_type_is_quoted() {
    for value in [
        "[1,2]",
        "{a: 1}",
        "[]",
        "{}",
        "yes",
        "No",
        "ON",
        "off",
        "y",
        "N",
        "True",
        "NULL",
        "0x1F",
        "0o17",
        "0b101",
        "1_000",
        "-5",
        "+5",
        ".5",
        "5.",
        "1e3",
        ".inf",
        "-.INF",
        ".NaN",
        "inf",
        "nan",
        "2024-01-15",
        "2024-1-5",
        "=",
        "<<",
    ] {
        assert_eq!(
            yaml(&format!("A={value}")),
            format!("A: \"{value}\"\n"),
            "{value}"
        );
    }
}

/// A plain scalar that starts with an indicator is markup, or an error.
#[test]
fn a_value_that_starts_with_an_indicator_is_quoted() {
    for value in [
        "- x",
        "-x",
        "?x",
        "&a",
        "*a",
        "!t",
        "|",
        ">",
        "'s'",
        "\"d\"",
        "%x",
        "@scope/pkg",
        "`t`",
        ",a",
        "]",
        "}",
    ] {
        let quoted = value.replace('\\', "\\\\").replace('"', "\\\"");
        assert_eq!(
            yaml(&format!(
                "A=\"{}\"",
                value.replace('\\', "\\\\").replace('"', "\\\"")
            )),
            format!("A: \"{quoted}\"\n"),
            "{value}"
        );
    }
}

#[test]
fn a_value_with_edge_space_or_a_control_character_is_quoted() {
    assert_eq!(yaml("A=\"  x\""), "A: \"  x\"\n");
    assert_eq!(yaml("A=\"x  \""), "A: \"x  \"\n");
    assert_eq!(yaml("A=\"x\\ny\""), "A: \"x\\ny\"\n");
    assert_eq!(yaml("A=\"x\\ry\""), "A: \"x\\ry\"\n");
    assert_eq!(yaml("A=\"x\u{1}y\""), "A: \"x\\x01y\"\n");
    assert_eq!(
        yaml("A=\"x\u{85}y\u{2028}z\u{2029}\""),
        "A: \"x\\Ny\\Lz\\P\"\n"
    );
    assert_eq!(yaml("A=\"a\\\\b\\\"c: d\""), "A: \"a\\\\b\\\"c: d\"\n");
}

#[test]
fn a_value_or_a_key_with_a_tab_is_quoted_and_written_as_an_escape() {
    assert_eq!(yaml("A=a\tb"), "A: \"a\\tb\"\n");
    assert_eq!(yaml("\"A\tB\"=1"), "\"A\\tB\": \"1\"\n");
}

/// `main` writes `{}`, where no lines at all would read back as no document.
#[test]
fn a_source_with_no_entry_is_an_empty_mapping() {
    assert_eq!(yaml("# only a comment"), "{}\n");
    assert_eq!(yaml("not an entry"), "{}\n");
}

#[test]
fn a_url_stays_quoted_for_its_colon() {
    assert_eq!(
        yaml("A=postgres://localhost:5432/db"),
        "A: \"postgres://localhost:5432/db\"\n"
    );
}

#[test]
fn a_key_is_quoted_as_it_always_was_and_when_it_reads_as_another_type() {
    assert_eq!(
        yaml("A-B=1\n=x\n1=n\nyes=y\na b=c\n\"k:l\"=1"),
        "\"1\": \"n\"\n\"A-B\": \"1\"\n\"yes\": \"y\"\na b: c\n\"k:l\": \"1\"\n"
    );
}

#[test]
fn a_key_keeps_its_place_as_in_the_json() {
    assert_eq!(yaml("B=1\n2=x\nA=2\nB=3"), "\"2\": x\nB: \"3\"\nA: \"2\"\n");
}

#[test]
fn the_output_is_bounded() {
    let value = "x".repeat(1024 * 1024);
    let source = (0..70).fold(String::new(), |source, n| {
        source + &format!("K{n}={value}\n")
    });
    assert_eq!(
        env_to_yaml(&source).unwrap_err(),
        "Output is too large (more than 64 MiB)"
    );
    assert_eq!(crate::yaml::MAX_OUTPUT_BYTES, 64 * 1024 * 1024);
}

/// The text may be as long as the limit, and no longer.
#[test]
fn the_limit_is_in_bytes_and_the_text_at_it_is_kept() {
    let (key, value) = ("K".to_owned(), serde_json::Value::String("v".to_owned()));
    let entries = [(&key, &value)];
    assert_eq!(
        crate::yaml::write_within(&entries, 6),
        Ok("K: v\n".to_owned())
    );
    assert_eq!(
        crate::yaml::write_within(&entries, 5),
        Ok("K: v\n".to_owned())
    );
    assert!(crate::yaml::write_within(&entries, 4).is_err());
}

#[test]
fn a_control_character_is_written_as_two_hex_digits() {
    assert_eq!(
        yaml("A=\"x\u{90}y\u{1f}z\u{7f}\""),
        "A: \"x\\x90y\\x1Fz\\x7F\"\n"
    );
}

#[test]
fn a_number_with_a_prefix_or_underscores_is_quoted_and_a_word_with_one_is_not() {
    for value in ["0x1_F", "0x_", "-0b1", "+0o7"] {
        assert_eq!(
            yaml(&format!("A={value}")),
            format!("A: \"{value}\"\n"),
            "{value}"
        );
    }
    for value in ["0x", "0x!", "0xg-h", "0z1", "x0x1", "0b", "0o"] {
        assert_eq!(
            yaml(&format!("A={value}")),
            format!("A: {value}\n"),
            "{value}"
        );
    }
}

#[test]
fn only_a_date_is_a_date() {
    for value in ["2024-01-15", "2024-1-5", "2024-01-15T10:00", "2024-12-31x"] {
        assert!(yaml(&format!("A={value}")).starts_with("A: \""), "{value}");
    }
    for value in [
        "abcd-01-01",
        "12345-01-01",
        "123-01-01",
        "2024-xx-01",
        "2024-123-01",
        "2024-01-xx",
        "2024-01-",
        "2024-01",
        "a2024",
        "a-b-c",
    ] {
        let written = yaml(&format!("A={value}"));
        assert!(!written.starts_with("A: \""), "{value} {written}");
    }
}

/// `main` quotes a key that holds a double or a single quote, and escapes it.
/// A backslash alone is no markup, so it stays bare.
#[test]
fn a_key_with_a_quote_is_in_double_quotes() {
    assert_eq!(yaml("\"a\\\"b\"=one"), "\"a\\\"b\": one\n");
    assert_eq!(yaml("\"a:\\\"b\"=one"), "\"a:\\\"b\": one\n");
    assert_eq!(yaml("\"a:\\b\"=one"), "\"a:\\\\b\": one\n");
    assert_eq!(yaml("\"a\\b\"=one"), "a\\b: one\n");
    assert_eq!(yaml("\"\\\"x\"=1"), "\"\\\"x\": \"1\"\n");
    assert_eq!(yaml("\"it's:\\\"\"=1"), "\"it's:\\\"\": \"1\"\n");
    assert_eq!(yaml("\"a:\\\"\\n\"=1"), "\"a:\\\"\\n\": \"1\"\n");
    assert_eq!(yaml("\"it's\"=1"), "\"it's\": \"1\"\n");
}

#[test]
fn a_scalar_with_a_byte_order_mark_is_quoted_so_it_is_not_taken_for_the_mark() {
    assert_eq!(yaml("\"\u{feff}TOKEN\"=one"), "\"\\uFEFFTOKEN\": one\n");
    assert_eq!(yaml("A=\"\u{feff}one\""), "A: \"\\uFEFFone\"\n");
}

/// A reader may drop a U+FEFF and refuse U+FFFE and U+FFFF, so none is written
/// bare, in a value or in a key (#1074).
#[test]
fn the_byte_order_mark_and_the_two_noncharacters_are_escapes() {
    assert_eq!(yaml("A=\"on\u{feff}e\""), "A: \"on\\uFEFFe\"\n");
    assert_eq!(yaml("A=\"on\u{fffe}e\""), "A: \"on\\uFFFEe\"\n");
    assert_eq!(yaml("A=\"on\u{ffff}e\""), "A: \"on\\uFFFFe\"\n");
    assert_eq!(yaml("\"k\u{ffff}\"=1"), "\"k\\uFFFF\": \"1\"\n");
    // A key with a quote and one of them cannot sit in single quotes.
    assert_eq!(yaml("\"a\\\"\u{feff}\"=1"), "\"a\\\"\\uFEFF\": \"1\"\n");
}
