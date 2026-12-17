// Named `early_` on purpose: cargo runs test files in name order, and `javascript.rs` (35 s) cannot judge YAML, so a mutant stops here before it gets there.
//! YAML escapes, trailing comments, `a : 1` and strings a reader would retype
//! (#761).
//!
//! These were `main`'s tests of the `parsers` wasm crate for its fix of #761
//! (`hardening_tests.rs`, in `1dd41908`), through the crate's public functions.

#[cfg(test)]
mod yaml_escape_cases {
    use logic_parsers::{format_yaml, get_yaml_parse_error, json_to_yaml, yaml_to_json};
    use serde_json::{Value, json};

    fn formatted(source: &str) -> Result<String, String> {
        format_yaml(source, 2, false)
    }

    fn as_json(source: &str) -> Result<Value, String> {
        yaml_to_json(source, 2).map(|json| serde_json::from_str(&json).unwrap())
    }

    /// `json` as YAML, as JSON to YAML writes it.
    fn emitted(json: &Value) -> String {
        json_to_yaml(&json.to_string()).unwrap()
    }

    /// `source` read as JSON; each case is read with an entry after it, so a map
    /// cut short fails.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "each case writes the expected value inline"
    )]
    fn assert_reads(source: &str, expected: Value) {
        assert_eq!(
            as_json(source).unwrap_or_else(|error| unreachable!("{source:?}: {error}")),
            expected,
            "{source:?}"
        );
    }

    /// An error from every entry point that reads YAML.
    fn assert_refused(source: &str, mentions: &str) {
        for result in [
            formatted(source).map(|_| ()),
            yaml_to_json(source, 2).map(|_| ()),
            get_yaml_parse_error(source).map_or(Ok(()), Err),
        ] {
            let error = result.expect_err(source);
            assert!(!error.starts_with("Invalid YAML"), "{source:?}: {error}");
            assert!(error.contains(mentions), "{source:?}: {error}");
        }
    }

    #[test]
    fn a_double_quoted_scalar_decodes_the_whole_escape_set() {
        let cases = [
            (
                r#""\0\a\b\t\n\v\f\r\e""#,
                "\0\u{7}\u{8}\t\n\u{b}\u{c}\r\u{1b}",
            ),
            (r#""\"\/\\\ ""#, "\"/\\ "),
            (r#""\N\_\L\P""#, "\u{85}\u{a0}\u{2028}\u{2029}"),
            (r#""\x41\u00e9\u00E9\U0001F600""#, "Aéé😀"),
            (r#""\ud83d\ude00 \uD83D\uDE00""#, "😀 😀"),
            (r#""C:\\new\\table""#, "C:\\new\\table"),
            ("\"\\\t\"", "\t"),
            (r#""é😀 \x41 日本""#, "é😀 A 日本"),
        ];
        for (quoted, text) in cases {
            let key = text;
            let text = Value::String(text.to_string());
            // A value, a block key, a flow value, a flow key and a list item.
            assert_reads(&format!("a: {quoted}\nz: 1"), json!({"a": text, "z": 1}));
            assert_reads(&format!("{quoted}: 1\nz: 2"), json!({key: 1, "z": 2}));
            assert_reads(
                &format!("a: [{quoted}, 2]\nz: 1"),
                json!({"a": [text, 2], "z": 1}),
            );
            assert_reads(
                &format!("a: {{{quoted}: 1, y: 2}}\nz: 1"),
                json!({"a": {key: 1, "y": 2}, "z": 1}),
            );
            assert_reads(&format!("- {quoted}\n- z"), json!([text, "z"]));
            assert_reads(
                &format!("- {quoted}: 1\n  y: 2\n- z"),
                json!([{key: 1, "y": 2}, "z"]),
            );
        }
    }

    #[test]
    fn single_quotes_and_plain_text_keep_their_backslashes() {
        assert_reads(
            r"a: 'C:\new \x41 \u00e9'",
            json!({"a": "C:\\new \\x41 \\u00e9"}),
        );
        assert_reads(r"a: C:\new \x41", json!({"a": "C:\\new \\x41"}));
    }

    #[test]
    fn a_bad_escape_is_an_error_not_text_passed_through() {
        let bad = [
            (r#""\q""#, "unknown escape `\\q`"),
            (r#""\d+""#, "unknown escape"),
            (r#""\ud83d""#, "surrogate"),
            (r#""\ude00""#, "surrogate"),
            (r#""\ud83dx""#, "surrogate"),
            (r#""\ud83d\u0041""#, "surrogate"),
            (r#""\ud83d\ud83d""#, "surrogate"),
            (r#""\u12""#, "4 hex digits"),
            (r#""\u12G4""#, "4 hex digits"),
            (r#""\u12é4""#, "4 hex digits"),
            (r#""\x4""#, "2 hex digits"),
            (r#""\xZZ""#, "2 hex digits"),
            (r#""\U0001F60""#, "8 hex digits"),
            (r#""\U00110000""#, "not a character"),
            (r#""\U0000D800""#, "not a character"),
            (r#""\x""#, "2 hex digits"),
        ];
        for (quoted, mentions) in bad {
            assert_refused(&format!("a: {quoted}"), mentions);
            assert_refused(&format!("{quoted}: 1"), mentions);
            assert_refused(&format!("a: [{quoted}]"), mentions);
            assert_refused(&format!("a: {{{quoted}: 1}}"), mentions);
            assert_refused(&format!("- {quoted}"), mentions);
            assert_refused(&format!("[{quoted}]"), mentions);
        }
        assert_refused("a: 1\nb: \"x\\q\"\nc: 3", "unknown escape");
    }

    #[test]
    fn a_trailing_comment_after_a_value_is_a_comment() {
        let cases = [
            ("a: 1 # note\nz: 2", r#"{"a": 1, "z": 2}"#),
            ("a: x y # note\nz: 2", r#"{"a": "x y", "z": 2}"#),
            ("a: x\t# note\nz: 2", r#"{"a": "x", "z": 2}"#),
            ("a: \"x # y\" # note\nz: 2", r#"{"a": "x # y", "z": 2}"#),
            (
                "a: 'it''s # y' # note\nz: 2",
                r#"{"a": "it's # y", "z": 2}"#,
            ),
            ("a: \"x\"   # note\nz: 2", r#"{"a": "x", "z": 2}"#),
            (
                "a: [1, \"b # c\"] # note\nz: 2",
                r#"{"a": [1, "b # c"], "z": 2}"#,
            ),
            ("a: {b: 1} # note\nz: 2", r#"{"a": {"b": 1}, "z": 2}"#),
            ("a: # note\nz: 2", r#"{"a": null, "z": 2}"#),
            ("a:   # note\n  b: 1\nz: 2", r#"{"a": {"b": 1}, "z": 2}"#),
            ("\"k\": # note\n  b: 1\nz: 2", r#"{"k": {"b": 1}, "z": 2}"#),
            ("- x # note\n- y", r#"["x", "y"]"#),
            ("- \"x # y\" # note\n- 'z' # n", r#"["x # y", "z"]"#),
            ("- # note\n- 1", "[null, 1]"),
            ("- a: 1 # n\n  b: 2 # m\n- c", r#"[{"a": 1, "b": 2}, "c"]"#),
            ("-\n  - x # n\n  - y # m", r#"[["x", "y"]]"#),
            (
                "a: | # note\n  t # kept\n  # also kept\nz: 2",
                r#"{"a": "t # kept\n# also kept\n", "z": 2}"#,
            ),
            ("a: >- # note\n  t\nz: 2", r#"{"a": "t", "z": 2}"#),
            ("a: x | # y", r#"{"a": "x |"}"#),
            ("x y # note", r#""x y""#),
            ("\"x\" # note", r#""x""#),
            ("a #b: 1", r#""a""#),
            // Not comments: no space before the hash, or inside quotes.
            ("a#b: c#d\nz: 1", r#"{"a#b": "c#d", "z": 1}"#),
            ("a: \"# not\"", r##"{"a": "# not"}"##),
            ("a: '# not'", r##"{"a": "# not"}"##),
            ("a: \"x\"#y", r##"{"a": "\"x\"#y"}"##),
            ("- 'it''s' # c", r#"["it's"]"#),
            ("a: it's # c", r#"{"a": "it's"}"#),
            ("a: it's here # c", r#"{"a": "it's here"}"#),
        ];
        for (source, expected) in cases {
            let expected: Value = serde_json::from_str(expected).unwrap();
            assert_reads(source, expected.clone());
            assert_eq!(get_yaml_parse_error(source), None, "{source:?}");
            assert_eq!(
                as_json(&formatted(source).unwrap()).unwrap(),
                expected,
                "{source:?}"
            );
        }
        assert_eq!(formatted("a: 1 # note").unwrap(), "a: 1\n");
    }

    #[test]
    fn a_comment_inside_a_block_scalar_stays() {
        assert_reads(
            "- run: |\n    echo a # b\n    # c\n  name: x # n\n",
            json!([{"run": "echo a # b\n# c\n", "name": "x"}]),
        );
    }

    #[test]
    fn whitespace_before_the_colon_is_not_part_of_the_key() {
        let cases = [
            ("a : 1\nz : 2", r#"{"a": 1, "z": 2}"#),
            ("a  : 1", r#"{"a": 1}"#),
            ("a\t: 1", r#"{"a": 1}"#),
            ("a :\n  b : 1\nz: 2", r#"{"a": {"b": 1}, "z": 2}"#),
            ("a : # note\nz: 2", r#"{"a": null, "z": 2}"#),
            ("\"a\" : 1\nz: 2", r#"{"a": 1, "z": 2}"#),
            ("'a' : 1\nz: 2", r#"{"a": 1, "z": 2}"#),
            ("\"a\"  :\n  b: 1", r#"{"a": {"b": 1}}"#),
            ("- a : 1\n  b : 2\n- c", r#"[{"a": 1, "b": 2}, "c"]"#),
            (
                "x: {a : 1, \"b\" : 2}\nz: 3",
                r#"{"x": {"a": 1, "b": 2}, "z": 3}"#,
            ),
            ("{a : 1, 'b' : [2]}", r#"{"a": 1, "b": [2]}"#),
            ("a : |\n  t\nz: 1", r#"{"a": "t\n", "z": 1}"#),
            // Not entries: no space after the colon.
            ("a :b", r#""a :b""#),
            ("a :b: 1", r#"{"a :b": 1}"#),
        ];
        for (source, expected) in cases {
            let expected: Value = serde_json::from_str(expected).unwrap();
            assert_reads(source, expected.clone());
            assert_eq!(
                as_json(&formatted(source).unwrap()).unwrap(),
                expected,
                "{source:?}"
            );
        }
    }

    #[test]
    fn comments_and_escapes_stay_linear_and_never_split_a_character() {
        let big = "x".repeat(1_000_000);
        assert_reads(&format!("a: {big} # note\nz: 1"), json!({"a": big, "z": 1}));
        assert_reads(
            &format!("a: \"{big}\" # note\nz: 1"),
            json!({"a": big, "z": 1}),
        );
        assert_reads(
            &format!("a: \"{}\"\nz: 1", "\\x41".repeat(200_000)),
            json!({"a": "A".repeat(200_000), "z": 1}),
        );
        assert_reads(
            &format!("a: [\"{big}\"] # note\nz: 1"),
            json!({"a": [big], "z": 1}),
        );
        let comments = "# one\n".repeat(100_000);
        assert_reads(
            &format!("{comments}a: 1 # n\n{comments}b: 2 # n"),
            json!({"a": 1, "b": 2}),
        );
        let items = "- x # n\n".repeat(100_000);
        assert_eq!(as_json(&items).unwrap().as_array().unwrap().len(), 100_000);
        let hashes = " #".repeat(200_000);
        assert_reads(&format!("a: x{hashes}"), json!({"a": "x"}));
        assert_reads(&format!("a: \"x\"{hashes}"), json!({"a": "x"}));

        // Multibyte text next to every delimiter: no panic, same text back.
        assert_reads(
            "é: \"日本\\x41😀\" # ¢ 😀\n😀 : 'ü' # ö",
            json!({"é": "日本A😀", "😀": "ü"}),
        );
        assert_refused("a: \"\\é\"", "unknown escape");
        assert_refused("é: \"\\xé1\"", "2 hex digits");
    }

    /// Strings that a YAML 1.1 reader (`PyYAML`) or a 1.2 reader reads as
    /// something other than a string, or that start with an alias, anchor or tag.
    const RETYPED: &[&str] = &[
        "yes",
        "Yes",
        "YES",
        "no",
        "No",
        "NO",
        "on",
        "On",
        "ON",
        "off",
        "Off",
        "OFF",
        "y",
        "Y",
        "n",
        "N",
        "true",
        "True",
        "TRUE",
        "false",
        "False",
        "FALSE",
        "null",
        "Null",
        "NULL",
        "~",
        "0x1F",
        "0xff",
        "0o17",
        "0b1",
        "0b1010",
        "017",
        "1_000",
        "1_000.5",
        "-1_0",
        "12:30:45",
        "190:20:30",
        "1",
        "-1",
        "+1",
        "1.5",
        ".5",
        "-.5",
        "1.",
        "1e3",
        "1E-3",
        "1.5e+3",
        ".inf",
        "-.inf",
        "+.inf",
        ".Inf",
        ".INF",
        ".nan",
        ".NaN",
        ".NAN",
        "inf",
        "nan",
        "2024-01-15",
        "2001-12-14",
        "2024-1-5",
        "2001-12-14t21:59:43.10-05:00",
        "2001-12-14 21:59:43.10 -5",
        "<<",
        "=",
        "*alias",
        "*",
        "!tag",
        "!!str",
        "!",
        "&anchor",
        "&",
        "&a b",
        "*a b",
        "!t v",
        "@x",
        "`x",
        "%x",
        "? x",
        "?x",
        "|",
        ">",
        "| x",
        "> x",
        "- x",
        "-",
        "[x]",
        "{x}",
        ",x",
        "#x",
        "x #y",
        "a: b",
        "",
        " ",
        " lead",
        "trail ",
        "- ",
        "'q",
        "\"q",
    ];

    #[test]
    fn a_string_a_yaml_reader_would_retype_is_quoted() {
        for text in RETYPED {
            let out = emitted(&json!(text));
            assert!(out.starts_with('"'), "{text:?} -> {out:?}");
            assert_eq!(as_json(&out).unwrap(), json!(text), "{text:?} -> {out:?}");
            let value = json!({ *text: [text, {"k": text}] });
            let out = emitted(&value);
            assert_eq!(as_json(&out).unwrap(), value, "{text:?} -> {out:?}");
            assert!(out.starts_with('"'), "key {text:?} -> {out:?}");
            let quoted = serde_json::to_string(text).unwrap();
            assert!(
                out.contains(&format!("- {quoted}\n")),
                "{text:?} -> {out:?}"
            );
        }
    }

    #[test]
    fn a_number_a_bool_and_plain_words_stay_bare() {
        assert_eq!(
            emitted(
                &json!({"a": 1, "b": true, "c": 1.5, "d": null, "e": -2, "f": 2.5, "g": false})
            ),
            "a: 1\nb: true\nc: 1.5\nd: null\ne: -2\nf: 2.5\ng: false\n"
        );
        assert_eq!(
            emitted(&json!({"name": "web", "image": "nginx:1.25"})),
            "name: web\nimage: \"nginx:1.25\"\n"
        );
        for text in [
            "web",
            "ok",
            "yesterday",
            "online",
            "offline",
            "none",
            "nope",
            "0xyz",
            "1_a",
            "a_1",
            "2024-01-15x",
            "x*y",
            "a!b",
            "a&b",
            "v1.2.3",
            "1.2.3",
            "a=b",
            "<<<",
            "==",
        ] {
            assert_eq!(emitted(&json!(text)), format!("{text}\n"), "{text:?}");
        }
    }

    #[test]
    fn the_formatter_writes_a_source_plain_scalar_back_plain() {
        // The reader cannot tell `yes` from `"yes"`, and a plain `on:` of a
        // workflow must not change type for a YAML 1.1 reader, so the formatter
        // quotes none of these.
        let source = "name: CI\non:\n  push:\n    branches:\n      - main\nyes: yes\nno: off\nwhen: 2024-01-15\nhex: 0x1F\nref: *alias\nstamp: !!str 5\nanchor: &a x\nmerge: <<\n";
        assert_eq!(formatted(source).unwrap(), source);
        assert_eq!(formatted("on: [a]").unwrap(), "on:\n  - a\n");
    }

    #[test]
    fn json_to_yaml_round_trips_the_tricky_strings() {
        for text in RETYPED {
            let value = json!({ "k": text, *text: 1, "list": [text] });
            let yaml = emitted(&value);
            assert_eq!(as_json(&yaml).unwrap(), value, "{text:?}:\n{yaml}");
        }
    }

    #[test]
    fn a_control_or_line_separator_character_is_escaped() {
        // A YAML reader refuses raw C0/C1 controls, and reads U+0085, U+2028 and
        // U+2029 as line breaks, so they are written as escapes the reader decodes.
        for text in [
            "a\u{1}b",
            "\u{7f}",
            "x\u{85}y",
            "\u{2028}",
            "p\u{2029}q",
            "\u{8}\u{b}\u{c}\u{1b}",
            "\u{feff}x",
        ] {
            let out = emitted(&json!(text));
            assert!(
                out.starts_with('"') && out.is_ascii(),
                "{text:?} -> {out:?}"
            );
            assert_eq!(as_json(&out).unwrap(), json!(text), "{text:?} -> {out:?}");
            let value = json!({ text: [text] });
            assert_eq!(as_json(&emitted(&value)).unwrap(), value, "{text:?}");
        }
        assert_eq!(emitted(&json!("a\u{85}")), "\"a\\N\"\n");
        assert_eq!(emitted(&json!("é\u{a0}日本😀")), "é\u{a0}日本😀\n");
    }

    #[test]
    fn a_hash_in_a_quoted_value_after_a_tag_or_an_anchor_is_text() {
        // The reader keeps a tag or an anchor as text, and the quotes after it.
        for (source, value) in [
            ("a: !!str \"x # y\"\nz: 1", "!!str \"x # y\""),
            ("a: &b 'x # y'\nz: 1", "&b 'x # y'"),
            ("a: &b !!str \"x # y\" # note\nz: 1", "&b !!str \"x # y\""),
            ("a: !!str x # note\nz: 1", "!!str x"),
            ("a: &b # note\nz: 1", "&b"),
        ] {
            assert_reads(source, json!({"a": value, "z": 1}));
        }
        assert_reads(
            "- !!str \"x # y\" # note\n- 2",
            json!(["!!str \"x # y\"", 2]),
        );
    }

    #[test]
    fn strings_a_reader_would_retype_or_refuse_are_quoted_at_the_edges_too() {
        for (text, written) in [
            (".1_2", "\".1_2\""),
            ("-.1_2", "\"-.1_2\""),
            ("x\u{fffe}", "\"x\\uFFFE\""),
            ("x\u{ffff}", "\"x\\uFFFF\""),
        ] {
            let value = json!({ "a": text });
            let out = emitted(&value);
            assert_eq!(out.trim_end(), format!("a: {written}"));
            assert_eq!(as_json(&out).unwrap(), value);
        }
    }

    #[test]
    fn a_comment_after_an_anchored_flow_collection_is_a_comment() {
        // Kept, the hash would have the formatter quote the value, and the anchor
        // with it: `*items` would then name nothing.
        let source = "a: &items [one, two] # note\nb: *items\n";
        assert_eq!(
            formatted(source).unwrap(),
            "a: &items [one, two]\nb: *items\n"
        );
        for (source, value) in [
            ("- &x [1, \"b # c\"] # note", "&x [1, \"b # c\"]"),
            ("- &x [a#b]", "&x [a#b]"),
            // A quote inside a plain entry is text, and opens nothing.
            (
                "- &x [say \", \"a # b\", tail] # note",
                "&x [say \", \"a # b\", tail]",
            ),
            (
                "- &x [ !!str 'a # b', &y \"c # d\"] # n",
                "&x [ !!str 'a # b', &y \"c # d\"]",
            ),
            ("- &x [x:\"a, 'b # c'] # n", "&x [x:\"a, 'b # c']"),
            ("- &x [[a]:\"b # c\", 2] # note", "&x [[a]:\"b # c\", 2]"),
            ("- &x [? \"a # b\"] # note", "&x [? \"a # b\"]"),
            (
                "- &x [!<tag:yaml.org,2002:str> \"a] # b\"] # note",
                "&x [!<tag:yaml.org,2002:str> \"a] # b\"]",
            ),
            // A comment with a bracket in it is kept: cutting there could cut text.
            ("- &x [1] # see [2]", "&x [1] # see [2]"),
        ] {
            assert_reads(source, json!([value]));
        }
        assert_reads(
            "k: !!map {a: 'it''s # y', b: it's} # note",
            json!({"k": "!!map {a: 'it''s # y', b: it's}"}),
        );
        assert_reads(
            "k: &x {\"a\" :\"b # c\", d: 2} # note",
            json!({"k": "&x {\"a\" :\"b # c\", d: 2}"}),
        );
        assert_reads(
            "k: &x {\"a # b\":'c # d', e: \"f # g\"} # note",
            json!({"k": "&x {\"a # b\":'c # d', e: \"f # g\"}"}),
        );
    }

    #[test]
    fn a_colon_in_a_quoted_scalar_after_a_tag_or_an_anchor_is_text() {
        assert_reads(
            "- !!str \"Issue #123: fix login\"",
            json!(["!!str \"Issue #123: fix login\""]),
        );
        assert_reads("&x 'a: b' # note", json!("&x 'a: b'"));
        assert_reads("- &x \"a: b\": 1", json!([{"&x \"a: b\"": 1}]));
        assert_reads("!!str a: b", json!({"!!str a": "b"}));
    }

    #[test]
    fn a_tab_may_follow_the_colon_of_a_key() {
        for (source, expected) in [
            ("a:\t\"x # y\"", r#"{"a": "x # y"}"#),
            ("a:\t\"x # y\" # note\nz:\t2", r#"{"a": "x # y", "z": 2}"#),
            ("\"a\":\t1 # note", r#"{"a": 1}"#),
            ("- a:\t1\n  b:\t'p # q'", r#"[{"a": 1, "b": "p # q"}]"#),
            ("a:\tb: c", r#"{"a": "b: c"}"#),
        ] {
            assert_reads(source, serde_json::from_str(expected).unwrap());
        }
    }

    #[test]
    fn an_escaped_line_break_joins_the_lines() {
        assert_reads("[\"one \\\n   two\"]", json!(["one two"]));
        assert_reads("[\"one\\\r\n\ttwo\"]", json!(["onetwo"]));
        assert_reads("{\"k\\\n  ey\": 1}", json!({"key": 1}));
        // A blank line after it is a line break of the text.
        assert_reads("[\"one\\\n\n  two\"]", json!(["one\ntwo"]));
        assert_reads("[\"one\\\n  \\ two\"]", json!(["one two"]));
    }

    #[test]
    fn the_line_separators_have_their_own_escapes() {
        assert_eq!(emitted(&json!("a\u{2028}")), "\"a\\L\"\n");
        assert_eq!(emitted(&json!("a\u{2029}")), "\"a\\P\"\n");
        assert_eq!(emitted(&json!("\u{feff}")), "\"\\uFEFF\"\n");
        assert_eq!(emitted(&json!("\u{1}")), "\"\\x01\"\n");
    }

    #[test]
    fn only_a_date_of_digits_is_quoted_as_one() {
        for text in ["2024-01-15", "2024-1-5", "0000-12-31"] {
            assert_eq!(emitted(&json!(text)), format!("\"{text}\"\n"), "{text}");
        }
        for text in [
            "2024-aa-15",
            "2024-01-xx",
            "abcd-01-15",
            "2024-01",
            "2024-01-15-01",
            "24-01-15",
            "20245-01-15",
            "2024-123-15",
            "2024-01-123",
            "2024--15",
            "2024-01-",
        ] {
            assert_eq!(emitted(&json!(text)), format!("{text}\n"), "{text}");
        }
    }

    #[test]
    fn a_radix_prefix_with_only_underscores_is_quoted() {
        // PyYAML resolves these as integers, then fails on them.
        for text in ["0x_", "0b_", "-0x__"] {
            assert_eq!(emitted(&json!(text)), format!("\"{text}\"\n"));
        }
        assert_eq!(emitted(&json!("0x")), "0x\n");
    }
}
