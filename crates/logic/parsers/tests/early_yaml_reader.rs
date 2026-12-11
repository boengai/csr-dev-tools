// Named `early_` on purpose: cargo runs test files in name order, and `javascript.rs` (35 s) cannot judge YAML, so a mutant stops here before it gets there.
//! The YAML that the subset reader cannot read is refused, not cut short
//! (#709), and the YAML it reads whole is read as a YAML library reads it.
//!
//! These were `main`'s tests of the `parsers` wasm crate for its fix of #709
//! (`hardening_tests.rs`, in `b7246b85`), through the crate's public functions.

#[cfg(test)]
mod yaml_cases {
    use logic_parsers::{format_yaml, get_yaml_parse_error, json_to_yaml, yaml_to_json};

    fn formatted(source: &str) -> Result<String, String> {
        format_yaml(source, 2, false)
    }

    pub(super) fn as_json(source: &str) -> Result<serde_json::Value, String> {
        yaml_to_json(source, 2).map(|json| serde_json::from_str(&json).unwrap())
    }

    /// `json` as YAML, as JSON to YAML writes it.
    fn emitted(json: &serde_json::Value) -> String {
        json_to_yaml(&json.to_string()).unwrap()
    }

    // -- #709: YAML the subset reader cannot read is refused, not cut short --

    /// An error from every entry point that reads YAML. The page prefixes it with
    /// `Invalid YAML: ` itself (`narrateParseError`), so the reason must not.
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
    fn a_leading_document_start_marker_is_read() {
        for source in [
            "---\na: 1",
            "---\na: 1\n",
            "# c\n---\na: 1",
            "--- # c\na: 1",
        ] {
            assert_eq!(formatted(source).unwrap(), "a: 1\n", "{source:?}");
            assert_eq!(as_json(source).unwrap(), serde_json::json!({"a": 1}));
            assert_eq!(get_yaml_parse_error(source), None, "{source:?}");
        }
        assert_eq!(formatted("---\n- 1\n- 2").unwrap(), "- 1\n- 2\n");
        assert_eq!(formatted("---\nplain").unwrap(), "plain\n");
        assert_eq!(
            formatted("---\na:\n  b: 1\nc: 2").unwrap(),
            "a:\n  b: 1\nc: 2\n"
        );
    }

    #[test]
    fn a_directive_before_the_document_start_marker_is_read() {
        for source in ["%YAML 1.2\n---\na: 1", "# c\n%YAML 1.2\n# d\n---\na: 1"] {
            assert_eq!(formatted(source).unwrap(), "a: 1\n", "{source:?}");
            assert_eq!(as_json(source).unwrap(), serde_json::json!({"a": 1}));
        }
        assert_eq!(formatted("%YAML 1.2\n---\n[1, 2]").unwrap(), "- 1\n- 2\n");
    }

    #[test]
    fn a_directive_without_a_document_start_marker_is_refused_not_dropped() {
        assert_refused("%YAML 1.2\na: 1", "%YAML 1.2");
    }

    #[test]
    fn a_percent_key_is_still_a_key() {
        assert_eq!(as_json("%a: 1").unwrap(), serde_json::json!({"%a": 1}));
    }

    #[test]
    fn a_bare_document_start_marker_is_an_empty_document() {
        assert_eq!(formatted("---").unwrap(), "null\n");
        assert_eq!(as_json("---").unwrap(), serde_json::Value::Null);
        assert_eq!(formatted("---\n# c").unwrap(), "null\n");
    }

    #[test]
    fn a_second_document_is_refused() {
        for source in [
            "a: 1\n---\nb: 2",
            "---\na: 1\n---\nb: 2",
            "a: 1\n--- b",
            "- 1\n---\n- 2",
            "x\n---\ny",
            "---\n---\na: 1",
            "---\n--- a: 1",
            "---\n---\n[1]",
            "---\n--- [1]",
            "# c\n---\n---\n{a: 1}",
            "[1]\n---\n[2]",
            "[1]\n--- [2]",
            "[1]\n---\nb: 2",
        ] {
            assert_refused(source, "second document");
        }
    }

    #[test]
    fn an_empty_trailing_document_loses_nothing() {
        assert_eq!(formatted("a: 1\n---").unwrap(), "a: 1\n");
        assert_eq!(formatted("a: 1\n---\n# c\n").unwrap(), "a: 1\n");
        assert_eq!(formatted("[1]\n---").unwrap(), "- 1\n");
    }

    #[test]
    fn content_after_a_document_end_marker_is_refused() {
        for source in [
            "a: 1\n...\nb: 2",
            "a: 1\n...\n---\nb: 2",
            "---\na: 1\n...\n%YAML 1.2\n---\nb: 2",
            "[1]\n...\nb: 2",
            "[1]\r# c\r...\rb: 2",
        ] {
            assert_refused(source, "after the document end");
        }
    }

    #[test]
    fn a_bare_trailing_document_end_marker_is_read() {
        for source in [
            "a: 1\n...",
            "a: 1\n...\n",
            "a: 1\n... # end\n# c\n",
            "---\na: 1\n...",
        ] {
            assert_eq!(formatted(source).unwrap(), "a: 1\n", "{source:?}");
            assert_eq!(as_json(source).unwrap(), serde_json::json!({"a": 1}));
        }
    }

    #[test]
    fn an_over_indented_line_is_refused() {
        assert_refused("a: 1\n  b: 2", "b: 2");
        assert_refused("a:\n  b: 1\n    c: 2", "c: 2");
        assert_refused("a: x\n  continued", "continued");
        assert_refused("- 1\n  - 2", "- 2");
        assert_refused("---\na: 1\n  b: 2", "b: 2");
    }

    #[test]
    fn an_anchored_block_value_is_refused_not_emptied() {
        assert_refused("a: &x\n  b: 1\nc: *x", "anchor");
        assert_refused("a: &x\n  - 1\nc: *x", "anchor");
        assert_refused("- &x\n  b: 1\n- *x", "anchor");
        assert_refused("a: !!map\n  b: 1", "tag");
        // An anchor on a scalar, or on nothing, is kept as it was.
        assert_eq!(formatted("a: &x 1\nb: *x").unwrap(), "a: &x 1\nb: *x\n");
        assert_eq!(formatted("a: &x\nb: *x").unwrap(), "a: &x\nb: *x\n");
    }

    #[test]
    fn content_the_reader_stops_at_is_refused() {
        assert_refused("a: 1\n- 2", "- 2");
        assert_refused("- 1\na: 2", "a: 2");
    }

    #[test]
    fn a_sequence_at_its_key_s_indent_is_read() {
        // `key:` then `- item` at the same indent is valid YAML, common in Kubernetes
        // manifests: it was cut short before #709, and must not be refused after it.
        assert_eq!(
            as_json("a:\n- 1\n- 2").unwrap(),
            serde_json::json!({"a": [1, 2]})
        );
        assert_eq!(
            as_json("containers:\n- name: x\n  image: y\nkind: Pod").unwrap(),
            serde_json::json!({"containers": [{"name": "x", "image": "y"}], "kind": "Pod"})
        );
        assert_eq!(
            as_json("spec:\n  ports:\n  - 80\n  - 443\n  host: h").unwrap(),
            serde_json::json!({"spec": {"ports": [80, 443], "host": "h"}})
        );
        assert_eq!(
            as_json("- name: x\n  ports:\n  - 80\n  - 81\n  tag: t\n- name: y").unwrap(),
            serde_json::json!([{"name": "x", "ports": [80, 81], "tag": "t"}, {"name": "y"}])
        );
        assert_eq!(formatted("a:\n- 1\nb: 2").unwrap(), "a:\n  - 1\nb: 2\n");
        assert_eq!(get_yaml_parse_error("a:\n- 1"), None);
    }

    #[test]
    fn yaml_that_was_read_whole_is_unchanged() {
        assert_eq!(
            formatted("a:\n  b: 1\n  c: [1, 2]\nd:\n  - x\n  - y: 1\n    z: 2\n").unwrap(),
            "a:\n  b: 1\n  c:\n    - 1\n    - 2\nd:\n  - x\n  - y: 1\n    z: 2\n"
        );
        assert_eq!(
            formatted("a: |\n  one\n  two\nb: 1").unwrap(),
            "a: \"one\\ntwo\\n\"\nb: 1\n"
        );
        assert_eq!(formatted("a: ---").unwrap(), "a: ---\n");
        assert_eq!(formatted("a: 1\n# c\nb: 2").unwrap(), "a: 1\nb: 2\n");
    }

    #[test]
    fn a_sequence_item_s_map_reads_block_scalars_and_flow_values() {
        // The GitHub Actions `- run: |` shape: on main the value was `"|"` and the
        // script was lost; after #709's refusals it was refused. It is read now.
        assert_eq!(
            as_json("- run: |\n    a\n    b\n  name: x").unwrap(),
            serde_json::json!([{"run": "a\nb\n", "name": "x"}])
        );
        assert_eq!(
            as_json("steps:\n  - name: x\n    run: >\n      a\n      b\n  - name: y").unwrap(),
            serde_json::json!({"steps": [{"name": "x", "run": "a b\n"}, {"name": "y"}]})
        );
        assert_eq!(
            as_json("- a: [1, 2]\n  b: {c: 3}").unwrap(),
            serde_json::json!([{"a": [1, 2], "b": {"c": 3}}])
        );
    }

    #[test]
    fn an_empty_block_scalar_does_not_take_the_next_key() {
        assert_eq!(
            as_json("a: |\nb: 1").unwrap(),
            serde_json::json!({"a": "", "b": 1})
        );
        assert_eq!(as_json("a: |").unwrap(), serde_json::json!({"a": ""}));
        assert_eq!(
            as_json("- run: >\n  name: x").unwrap(),
            serde_json::json!([{"run": "", "name": "x"}])
        );
    }

    // -- Devin review on #733 --

    #[test]
    fn a_sequence_item_s_map_starts_where_its_first_key_does() {
        assert_eq!(
            as_json("-   run: |\n    name: demo").unwrap(),
            serde_json::json!([{"run": "", "name": "demo"}])
        );
        assert_eq!(
            as_json("-   a: 1\n    b: 2\n-   c: 3").unwrap(),
            serde_json::json!([{"a": 1, "b": 2}, {"c": 3}])
        );
    }

    #[test]
    fn an_empty_collection_is_written_as_one() {
        assert_eq!(
            formatted("- args: []\n  env: {}").unwrap(),
            "- args: []\n  env: {}\n"
        );
        assert_eq!(formatted("a: []\nb: {}").unwrap(), "a: []\nb: {}\n");
        assert_eq!(formatted("- []\n- {}").unwrap(), "- []\n- {}\n");
        assert_eq!(
            emitted(&serde_json::json!({"a": [], "b": [{}], "c": {"d": []}})),
            "a: []\nb:\n  - {}\nc:\n  d: []\n"
        );
        assert_eq!(emitted(&serde_json::json!([])), "[]\n");
        assert_eq!(emitted(&serde_json::json!({})), "{}\n");
    }

    #[test]
    fn a_quoted_flow_scalar_keeps_its_commas_and_brackets() {
        assert_eq!(
            as_json("- args: [\"one,two\"]\n  env: {\"NAME\": demo, 'k,2': \"a}b\"}").unwrap(),
            serde_json::json!([{"args": ["one,two"], "env": {"NAME": "demo", "k,2": "a}b"}}])
        );
        assert_eq!(
            as_json("a: ['x, y', \"]\", \"q\\\"]\"]").unwrap(),
            serde_json::json!({"a": ["x, y", "]", "q\"]"]})
        );
    }

    #[test]
    fn a_trailing_comma_in_a_flow_collection_adds_nothing() {
        assert_eq!(
            as_json("a: [hello,]").unwrap(),
            serde_json::json!({"a": ["hello"]})
        );
        assert_eq!(
            as_json("a: [hello, ]\nb: {c: 1, }").unwrap(),
            serde_json::json!({"a": ["hello"], "b": {"c": 1}})
        );
        assert_eq!(
            as_json("- args: [x,]").unwrap(),
            serde_json::json!([{"args": ["x"]}])
        );
    }

    #[test]
    fn a_block_scalar_s_chomping_indicator_is_kept() {
        assert_eq!(
            as_json("a: |-\n  x\nb: >-\n  y\n  z\nc: |+\n  w\nd: |\n  v").unwrap(),
            serde_json::json!({"a": "x", "b": "y z", "c": "w\n", "d": "v"})
        );
        assert_eq!(
            as_json("- run: |-\n    echo hello\n  name: Demo").unwrap(),
            serde_json::json!([{"run": "echo hello", "name": "Demo"}])
        );
    }

    #[test]
    fn text_after_a_flow_collection_is_refused_not_dropped() {
        assert_refused("- a: [1] ignored", "ignored");
        assert_refused("a: [1] ignored", "ignored");
        assert_refused("a: {b: 1} c", "c");
        assert_eq!(
            as_json("a: [1] # c").unwrap(),
            serde_json::json!({"a": [1]})
        );
    }

    #[test]
    fn a_tag_directive_is_refused_not_dropped() {
        assert_refused("%TAG !e! tag:example.com,2000:\n---\na: !e!foo bar", "%TAG");
        assert_refused("%YAML 1.2\n%TAG ! tag:example.com,2000:\n---\na: 1", "%TAG");
    }

    // -- Devin review on #733, round 2 --

    /// The formatter's output reads back as the value its source did.
    pub(super) fn assert_round_trips(source: &str) {
        let out = formatted(source).unwrap_or_else(|e| panic!("{source:?}: {e}"));
        assert_eq!(
            as_json(&out).unwrap_or_else(|e| panic!("{out:?}: {e}")),
            as_json(source).unwrap(),
            "{source:?} -> {out:?}"
        );
    }

    #[test]
    fn single_and_double_quotes_decode_differently() {
        assert_eq!(
            as_json(r#"a: {'a\n': 1, "a\n": 2}"#).unwrap(),
            serde_json::json!({"a": {"a\\n": 1, "a\n": 2}})
        );
        assert_eq!(
            as_json(r#"a: ['it''s, ok', 'x\ty', "q\\n"]"#).unwrap(),
            serde_json::json!({"a": ["it's, ok", "x\\ty", "q\\n"]})
        );
        assert_eq!(
            as_json(r"'k''s': 1").unwrap(),
            serde_json::json!({"k's": 1})
        );
        assert_eq!(
            as_json(r#""a\"b": 1"#).unwrap(),
            serde_json::json!({"a\"b": 1})
        );
        assert_eq!(
            as_json(r#""line\nbreak": 1"#).unwrap(),
            serde_json::json!({"line\nbreak": 1})
        );
    }

    #[test]
    fn a_string_that_would_read_as_something_else_is_quoted() {
        for source in [
            r#"["[one,two]"]"#,
            r#"a: "{x}""#,
            r#"a: "- x""#,
            r#"a: "|""#,
            r#"a: "'q""#,
            r#"a: "%x""#,
            r#"a: "@x""#,
            r#"a: " lead""#,
            r#"a: "trail ""#,
            "a: \"x\\ry\"",
        ] {
            assert_round_trips(source);
        }
    }

    #[test]
    fn a_control_character_in_a_string_is_escaped() {
        let value = serde_json::json!({"a": "x\u{0}y\rz\tw"});
        let yaml = emitted(&value);
        assert_eq!(yaml, "a: \"x\\0y\\rz\\tw\"\n");
        assert_eq!(as_json(&yaml).unwrap(), value);
    }

    #[test]
    fn a_document_end_marker_that_starts_the_source_is_refused() {
        assert_refused("...\na: 1", "after the document end");
        assert_refused("...\n---\na: 1", "after the document end");
        assert_eq!(formatted("...").unwrap(), "null\n");
    }

    #[test]
    fn a_header_is_a_header_only_when_nothing_but_a_comment_follows_it() {
        assert_eq!(
            as_json("a: | x\nb: 1").unwrap(),
            serde_json::json!({"a": "| x", "b": 1})
        );
        assert_eq!(
            as_json("a: |#c\nb: 1").unwrap(),
            serde_json::json!({"a": "|#c", "b": 1})
        );
        assert_eq!(
            as_json("a: |\n# c\nb: 1").unwrap(),
            serde_json::json!({"a": "", "b": 1})
        );
    }

    #[test]
    fn a_comment_after_a_flow_collection_needs_a_space() {
        assert_refused("a: [1]#c", "#c");
        assert_eq!(as_json("a: [1] #c").unwrap(), serde_json::json!({"a": [1]}));
    }

    #[test]
    fn a_lone_percent_is_not_a_directive() {
        assert_refused("%\n---\na: 1", "second document");
        assert_refused("%\na: 1", "directive");
    }

    #[test]
    fn a_directive_needs_the_document_start_marker_that_follows_it() {
        assert_eq!(
            as_json("%YAML 1.2\n---\na: 1").unwrap(),
            serde_json::json!({"a": 1})
        );
        assert_refused("%YAML 1.2\n# c\n--x\na: 1", "directive");
        // No `---` follows, so the line is not a directive but a scalar.
        assert_eq!(
            as_json("%YAML 1.2\n...").unwrap(),
            serde_json::json!("%YAML 1.2")
        );
        assert_refused("%YAML 1.2\n\nb: 1\n---\na: 1", "second document");
        assert_eq!(
            as_json("# c\n---\na: 1").unwrap(),
            serde_json::json!({"a": 1})
        );
        assert_refused("# c\n--- x\n%YAML 1.2\na: 1", "document");
    }

    #[test]
    fn a_refusal_quotes_up_to_forty_characters_of_the_line() {
        let exact = format!("a: 1\n- {}", "x".repeat(38));
        let over = format!("a: 1\n- {}", "x".repeat(39));
        assert_refused(&exact, &format!("\"- {}\"", "x".repeat(38)));
        assert_refused(&over, &format!("\"- {}...\"", "x".repeat(38)));
    }

    #[test]
    fn a_key_that_would_read_as_something_else_is_quoted() {
        let value = serde_json::json!({"true": 1, "True": 2, "1": 3, "null": 4, "line\nbreak": 5, "q\"k": 6});
        let yaml = emitted(&value);
        assert_eq!(as_json(&yaml).unwrap(), value, "{yaml}");
        assert_round_trips(r#"{"true": 1, "True": 2}"#);
    }

    #[test]
    fn a_flow_collection_or_block_scalar_after_a_dash_is_read() {
        assert_eq!(
            as_json("- []\n- {}\n- [1, x]\n- {a: 1}").unwrap(),
            serde_json::json!([[], {}, [1, "x"], {"a": 1}])
        );
        assert_eq!(
            as_json("- |\n  a\n  b\n- x").unwrap(),
            serde_json::json!(["a\nb\n", "x"])
        );
        let value = serde_json::json!([[], {}, {"a": []}]);
        assert_eq!(as_json(&emitted(&value)).unwrap(), value);
    }

    #[test]
    fn a_block_scalar_keeps_its_comment_and_blank_lines() {
        assert_eq!(
            as_json("- run: |\n    #!/bin/sh\n    echo a # not a comment\n\n    echo b\n  name: x")
                .unwrap(),
            serde_json::json!([{"run": "#!/bin/sh\necho a # not a comment\n\necho b\n", "name": "x"}])
        );
        assert_eq!(
            as_json("a: |+\n  x\n\n\nb: >\n  p\n  q\n\n  r\nc: |-\n  s\n\n").unwrap(),
            serde_json::json!({"a": "x\n\n\n", "b": "p q\nr\n", "c": "s"})
        );
        // `#` lines outside a block scalar are still comments.
        assert_eq!(
            as_json("a: |\n  x\n# c\nb: 1").unwrap(),
            serde_json::json!({"a": "x\n", "b": 1})
        );
    }

    #[test]
    fn bare_carriage_returns_end_lines() {
        assert_refused("a: 1\r---\rb: 2", "second document");
        assert_refused("%YAML 1.2\r%TAG ! tag:x:\r---\ra: 1", "%TAG");
        assert_eq!(
            as_json("a: 1\rb: 2").unwrap(),
            serde_json::json!({"a": 1, "b": 2})
        );
    }

    // -- Devin review on #733, round 3 --

    #[test]
    fn a_plain_scalar_is_not_read_as_quoted() {
        assert_eq!(
            as_json("a: 11\nb: level\nc: [11, level, 'q']\nd: xyzx").unwrap(),
            serde_json::json!({"a": 11, "b": "level", "c": [11, "level", "q"], "d": "xyzx"})
        );
        assert_eq!(
            as_json("11: a\nlevel: b").unwrap(),
            serde_json::json!({"11": "a", "level": "b"})
        );
    }

    #[test]
    fn a_multibyte_space_in_a_block_scalar_is_text_not_indent() {
        assert_eq!(
            as_json("a: |\n  \u{a0}first\n   \u{a0}#second\nb: 1").unwrap(),
            serde_json::json!({"a": "\u{a0}first\n \u{a0}#second\n", "b": 1})
        );
    }

    #[test]
    fn a_folded_scalar_keeps_the_breaks_around_a_more_indented_line() {
        assert_eq!(
            as_json("- >\n  hello\n    indented\n  world").unwrap(),
            serde_json::json!(["hello\n  indented\nworld"])
        );
        assert_eq!(
            as_json("a: >\n  p\n\n    q\n  r").unwrap(),
            serde_json::json!({"a": "p\n\n  q\nr"})
        );
    }

    #[test]
    fn a_literal_scalar_keeps_trailing_spaces_and_final_blank_lines() {
        assert_eq!(
            as_json("- |\n  hello  \n- world").unwrap(),
            serde_json::json!(["hello  \n", "world"])
        );
        assert_eq!(
            as_json("a: |\n  end  ").unwrap(),
            serde_json::json!({"a": "end  "})
        );
        assert_eq!(
            as_json("a: |+\n  x\n\n\n").unwrap(),
            serde_json::json!({"a": "x\n\n\n"})
        );
    }

    #[test]
    fn a_comment_below_a_block_scalar_s_text_is_a_comment() {
        assert_eq!(
            as_json("a: |\n    x\n  # comment\nb: 1").unwrap(),
            serde_json::json!({"a": "x\n", "b": 1})
        );
    }

    #[test]
    fn a_document_marker_string_is_quoted() {
        for value in ["---", "...", "--- x", "... y"] {
            let json = serde_json::json!(value);
            assert_eq!(as_json(&emitted(&json)).unwrap(), json, "{value}");
            let json = serde_json::json!([value]);
            assert_eq!(as_json(&emitted(&json)).unwrap(), json, "{value}");
        }
    }

    #[test]
    fn only_yaml_and_tag_lines_are_directives() {
        assert_eq!(as_json("%a: 1\n---").unwrap(), serde_json::json!({"%a": 1}));
    }

    // -- Devin review on #733, round 4 --

    #[test]
    fn an_unterminated_blank_last_line_adds_no_line_break() {
        assert_eq!(
            as_json("a: |+\n  hello\n  ").unwrap(),
            serde_json::json!({"a": "hello\n"})
        );
        assert_eq!(
            as_json("a: >+\n  hello\n  ").unwrap(),
            serde_json::json!({"a": "hello\n"})
        );
        assert_eq!(
            as_json("a: |+\n  hello\n\n").unwrap(),
            serde_json::json!({"a": "hello\n\n"})
        );
    }

    #[test]
    fn a_reserved_directive_before_the_document_start_is_skipped() {
        assert_eq!(
            as_json("%YAML 1.2\n%FOO example\n---\na: 1").unwrap(),
            serde_json::json!({"a": 1})
        );
        assert_eq!(
            as_json("%FOO bar baz\n---\na: 1").unwrap(),
            serde_json::json!({"a": 1})
        );
        assert_eq!(as_json("%a: 1\n---").unwrap(), serde_json::json!({"%a": 1}));
        assert_refused("%FOO x\n%TAG ! tag:x:\n---\na: 1", "%TAG");
    }

    #[test]
    fn an_empty_first_key_in_a_list_item_does_not_take_its_siblings() {
        assert_eq!(
            as_json("- a:\n  b: 1").unwrap(),
            serde_json::json!([{"a": null, "b": 1}])
        );
        assert_eq!(
            as_json("- a:\n    b: 1\n  c: 2").unwrap(),
            serde_json::json!([{"a": {"b": 1}, "c": 2}])
        );
        assert_eq!(
            as_json("- a:\n  - 1\n  b: 2").unwrap(),
            serde_json::json!([{"a": [1], "b": 2}])
        );
    }

    // -- Devin review on #733, round 5 --

    #[test]
    fn an_anchor_on_a_list_item_maps_value_is_refused_not_flattened() {
        assert_refused("- a: &x\n    b: 1", "anchor on a block collection");
        assert_refused("- k: 1\n  a: &x\n    b: 1", "anchor on a block collection");
        assert_refused("- a: 1\n    b: 2", "unexpected indentation");
    }

    #[test]
    fn a_comment_after_a_block_scalar_header_is_read() {
        assert_eq!(
            as_json("a: |- # details\n  text\nb: 1").unwrap(),
            serde_json::json!({"a": "text", "b": 1})
        );
        assert_eq!(
            as_json("- |+ # c\n  t\n").unwrap(),
            serde_json::json!(["t\n"])
        );
        assert_eq!(
            as_json("- a: |  # c\n    t\n").unwrap(),
            serde_json::json!([{"a": "t\n"}])
        );
        // `x |` is not a block scalar header, and ` # y` is a comment (#761).
        assert_eq!(
            as_json("a: x | # y").unwrap(),
            serde_json::json!({"a": "x |"})
        );
    }

    #[test]
    fn a_whitespace_only_line_in_a_block_scalar_keeps_its_text() {
        assert_eq!(
            as_json("a: |\n  x\n   \n  y\n").unwrap(),
            serde_json::json!({"a": "x\n \ny\n"})
        );
        assert_eq!(
            as_json("a: |\n  x\n    \n").unwrap(),
            serde_json::json!({"a": "x\n  \n"})
        );
        assert_eq!(
            as_json("a: |\n  x\n  \u{a0}\n  y\n").unwrap(),
            serde_json::json!({"a": "x\n\u{a0}\ny\n"})
        );
    }

    #[test]
    fn a_keep_scalar_of_only_blank_lines_keeps_them() {
        assert_eq!(
            as_json("a: |+\n\n\nb: 1\n").unwrap(),
            serde_json::json!({"a": "\n\n", "b": 1})
        );
        assert_eq!(
            as_json("a: >+\n\n\nb: 1\n").unwrap(),
            serde_json::json!({"a": "\n\n", "b": 1})
        );
        assert_eq!(
            as_json("a: |\n\n\nb: 1\n").unwrap(),
            serde_json::json!({"a": "", "b": 1})
        );
    }

    #[test]
    fn a_reserved_directive_named_like_tag_is_skipped() {
        assert_eq!(
            as_json("%TAGGED x\n---\na: 1\n").unwrap(),
            serde_json::json!({"a": 1})
        );
    }

    // -- Devin review on #733, round 6 --

    #[test]
    fn a_quoted_value_that_reads_like_a_header_and_comment_is_kept_whole() {
        assert_eq!(
            as_json("a: \"x: | #y\"").unwrap(),
            serde_json::json!({"a": "x: | #y"})
        );
        assert_eq!(
            as_json("a: 'k: | # c'\nb: 1").unwrap(),
            serde_json::json!({"a": "k: | # c", "b": 1})
        );
        assert_eq!(
            as_json("\"k #\": | # c\n  t\n").unwrap(),
            serde_json::json!({"k #": "t\n"})
        );
        assert_eq!(
            as_json("a: [\"x: | # y\"]").unwrap(),
            serde_json::json!({"a": ["x: | # y"]})
        );
        assert_eq!(
            as_json("- \"k: | # c\"").unwrap(),
            serde_json::json!(["k: | # c"])
        );
        assert_eq!(
            as_json("label: \"Status: | # pending\"").unwrap(),
            serde_json::json!({"label": "Status: | # pending"})
        );
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "a native test: only wasm32 traps on Instant::now"
    )]
    fn a_long_line_of_hashes_is_read_in_linear_time() {
        let line = format!("k:\n{}a: {}", " ".repeat(100_000), "x #".repeat(80_000));
        let started = std::time::Instant::now();
        drop(as_json(&line));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "{:?}",
            started.elapsed()
        );
    }

    #[test]
    fn a_block_scalar_at_the_end_without_a_line_break_has_none() {
        let cases = [
            ("a: |\n  text", r#"{"a": "text"}"#),
            ("a: >\n  one\n  two", r#"{"a": "one two"}"#),
            ("a: |+\n  text", r#"{"a": "text"}"#),
            ("a: |-\n  text", r#"{"a": "text"}"#),
            ("- run: |\n    echo 1", r#"[{"run": "echo 1"}]"#),
            ("a: |\n  x\n   \n  y", r#"{"a": "x\n \ny"}"#),
            ("a: |\n  text\nb: 1", r#"{"a": "text\n", "b": 1}"#),
        ];
        for (source, expected) in cases {
            let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
            assert_eq!(as_json(source).unwrap(), expected, "{source:?}");
            assert_round_trips(source);
        }
    }

    #[test]
    fn an_unterminated_last_line_keeps_its_spaces_past_the_indent() {
        let cases = [
            ("a: |\n  x\n    ", r#"{"a": "x\n  "}"#),
            ("a: |\n  x\n  ", r#"{"a": "x\n"}"#),
            ("a: |+\n  x\n\n  ", r#"{"a": "x\n\n"}"#),
            ("a: |+\n  x\n\n    ", r#"{"a": "x\n\n  "}"#),
            ("a: |+\n\n", r#"{"a": "\n"}"#),
            ("a: |+\n\n  ", r#"{"a": "\n"}"#),
        ];
        for (source, expected) in cases {
            let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
            assert_eq!(as_json(source).unwrap(), expected, "{source:?}");
        }
    }

    #[test]
    fn a_quoted_scalar_with_a_colon_is_not_a_key() {
        let cases = [
            (r#"- "Status: ok""#, r#"["Status: ok"]"#),
            ("- 'a: b'\n- c", r#"["a: b", "c"]"#),
            (r#""a: b""#, r#""a: b""#),
            (r#"- "a: b": 1"#, r#"[{"a: b": 1}]"#),
            ("- a: 1", r#"[{"a": 1}]"#),
        ];
        for (source, expected) in cases {
            let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
            assert_eq!(as_json(source).unwrap(), expected, "{source:?}");
            assert_round_trips(source);
        }
    }

    // -- Devin review on #733, round 8 --

    #[test]
    fn a_list_items_map_is_written_with_its_keys_in_one_column_at_any_indent() {
        let source = "a:\n  - k: 1\n    m:\n      - n: 2\n        o: [3]\n    p: x\n  - q\n";
        let value = as_json(source).unwrap();
        for indent in [2, 3, 4, 8] {
            let output = format_yaml(source, indent, false).unwrap();
            assert_eq!(
                as_json(&output).unwrap(),
                value,
                "indent {indent}:\n{output}"
            );
        }
        assert_eq!(
            format_yaml("- a: 1\n  b: 2", 4, false).unwrap(),
            "-   a: 1\n    b: 2\n"
        );
    }
}

/// A Kubernetes Deployment.
const DEPLOYMENT: &str = r#"apiVersion: apps/v1
kind: Deployment
metadata:
  name: web
  labels:
    app: web
    tier: "frontend"
spec:
  replicas: 3
  selector:
    matchLabels:
      app: web
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
      - name: web
        image: nginx:1.25
        ports:
        - containerPort: 80
          protocol: TCP
        env:
        - name: MODE
          value: production
        - name: EMPTY
          value: ""
        args: ["--port", "80", "--verbose"]
        resources: {}
"#;

/// What `PyYAML` 6 reads in [`DEPLOYMENT`].
const DEPLOYMENT_JSON: &str = r#"{"apiVersion": "apps/v1", "kind": "Deployment", "metadata": {"name": "web", "labels": {"app": "web", "tier": "frontend"}}, "spec": {"replicas": 3, "selector": {"matchLabels": {"app": "web"}}, "template": {"metadata": {"labels": {"app": "web"}}, "spec": {"containers": [{"name": "web", "image": "nginx:1.25", "ports": [{"containerPort": 80, "protocol": "TCP"}], "env": [{"name": "MODE", "value": "production"}, {"name": "EMPTY", "value": ""}], "args": ["--port", "80", "--verbose"], "resources": {}}]}}}}"#;

/// A GitHub Actions workflow.
const WORKFLOW: &str = r"name: CI
on:
  push:
    branches: [main]
  pull_request:
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install
        run: |
          #!/bin/sh
          set -e
          # install deps
          npm ci

          npm test -- --coverage
      - name: Folded
        run: >
          echo one
          echo two
      - name: Strip
        run: |-
          echo stripped
        env:
          TOKEN: ${{ secrets.TOKEN }}
";

/// What `PyYAML` 6 reads in [`WORKFLOW`] (YAML 1.2's `on` is a string, not 1.1's
/// `true`).
const WORKFLOW_JSON: &str = r##"{"name": "CI", "on": {"push": {"branches": ["main"]}, "pull_request": null}, "jobs": {"build": {"runs-on": "ubuntu-latest", "steps": [{"uses": "actions/checkout@v4"}, {"name": "Install", "run": "#!/bin/sh\nset -e\n# install deps\nnpm ci\n\nnpm test -- --coverage\n"}, {"name": "Folded", "run": "echo one echo two\n"}, {"name": "Strip", "run": "echo stripped", "env": {"TOKEN": "${{ secrets.TOKEN }}"}}]}}}"##;

#[cfg(test)]
mod real_files {
    use super::yaml_cases::{as_json, assert_round_trips};
    use super::*;

    /// Real files, each read as `PyYAML` 6 reads it, and the formatter's output
    /// read back as the same value.
    #[test]
    fn real_world_documents_read_as_a_yaml_library_reads_them() {
        for (source, expected) in [(DEPLOYMENT, DEPLOYMENT_JSON), (WORKFLOW, WORKFLOW_JSON)] {
            let expected: serde_json::Value = serde_json::from_str(expected).unwrap();
            assert_eq!(as_json(source).unwrap(), expected, "{source}");
            assert_round_trips(source);
        }
    }
}
