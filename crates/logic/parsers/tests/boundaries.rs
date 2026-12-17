//! Edges that a changed constant or a dropped step would move: the exact
//! nesting limit, and statements that stop before they end. They pin what
//! `cargo mutants -p logic-parsers` found no other test to pin (#524).

#[cfg(test)]
mod boundary_cases {
    use logic_parsers as parsers;

    /// A schema's error message, or `None` when it parses. The response is read
    /// as text: the JSON of a schema nested to the limit is itself too deep for
    /// `serde_json` to read back. Any other shape of response fails the test, so
    /// it cannot pass as a parse.
    fn schema_error(source: &str) -> Option<String> {
        let json = parsers::parse_protobuf_schema(source)
            .unwrap_or_else(|error| unreachable!("no response: {error}"));
        if json.starts_with("{\"schema\":") && json.ends_with(",\"success\":true}") {
            return None;
        }
        let Some(error) = json.strip_prefix("{\"error\":\"") else {
            unreachable!("neither a schema nor an error: {json}");
        };
        let (message, _) = error.split_once('"').unwrap_or((error, ""));
        Some(message.to_string())
    }

    /// `levels` keys nested one inside the other, and `leaf` inside the last.
    fn nested_yaml(levels: usize, leaf: &str) -> String {
        let mut source = String::new();
        for level in 0..levels {
            source.push_str(&" ".repeat(level));
            source.push_str("a:\n");
        }
        source.push_str(&" ".repeat(levels));
        source.push_str(leaf);
        source
    }

    #[test]
    fn a_flow_collection_counts_as_a_level_of_nesting() {
        assert!(parsers::yaml_to_json(&nested_yaml(126, "k: [1]"), 2).is_ok());
        assert_eq!(
            parsers::yaml_to_json(&nested_yaml(127, "k: [1]"), 2)
                .err()
                .as_deref(),
            Some("Nesting is too deep (more than 128 levels)")
        );
        assert_eq!(
            parsers::yaml_to_json(&nested_yaml(127, "k: {b: 1}"), 2)
                .err()
                .as_deref(),
            Some("Nesting is too deep (more than 128 levels)")
        );
        assert!(parsers::yaml_to_json(&nested_yaml(128, "k: v"), 2).is_ok());
        assert_eq!(
            parsers::yaml_to_json(&nested_yaml(129, "k: v"), 2)
                .err()
                .as_deref(),
            Some("Nesting is too deep (more than 128 levels)")
        );
    }

    #[test]
    fn sibling_messages_do_not_add_up_to_a_depth() {
        let source = "message A {}\n".repeat(300);
        assert_eq!(schema_error(&source), None);
        let nested = format!("message A {{ {} }}", "message B {} ".repeat(300));
        assert_eq!(schema_error(&nested), None);
    }

    #[test]
    fn a_message_nested_to_the_limit_parses_and_one_more_does_not() {
        let nest =
            |levels: usize| format!("{}{}", "message A { ".repeat(levels), "} ".repeat(levels));
        assert_eq!(schema_error(&nest(128)), None);
        assert_eq!(
            schema_error(&nest(129)).as_deref(),
            Some("Nesting is too deep (more than 128 levels)")
        );
    }

    #[test]
    fn a_statement_or_block_that_never_ends_is_an_error() {
        assert_eq!(
            schema_error("service S {").as_deref(),
            Some("Unterminated service block")
        );
        assert_eq!(
            schema_error("service S { rpc A(B) returns (C) { option x = 1; }").as_deref(),
            Some("Unterminated service block")
        );
        assert_eq!(
            schema_error("option java_package = \"a\"").as_deref(),
            Some("Unexpected end of input at line 1")
        );
        assert_eq!(
            schema_error("message A {\n int32 a = 1;\n option x = 1").as_deref(),
            Some("Unexpected end of input at line 3")
        );
    }

    #[test]
    fn a_service_block_ends_at_its_own_closing_brace() {
        assert_eq!(
            schema_error(
                "service S { rpc A(B) returns (C) { option x = 1; } rpc D(E) returns (F); }\n\
                 message M { int32 a = 1; }"
            ),
            None
        );
        // The first `}` closes the rpc body, so the message below it is not read
        // until the service's own `}`.
        assert!(schema_error("service S { rpc A(B) returns (C) { } message M { }").is_some());
    }
}
