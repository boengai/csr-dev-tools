//! What `JSONPath` Evaluator makes of what its engine answers: `main`'s
//! `compute`, `copyAll` and `createCachedJsonParser` in `JsonpathEvaluator.tsx`.
//! Parsing and evaluating are the jsonpath-plus bridge's (ADR-0033 §1), and so
//! are their tests (`crates/bridges/js/src/jsonpath*.spec.ts`).

mod refused;
mod sample;
mod shown;

pub use refused::Refused;
pub use sample::SAMPLE;
pub use shown::{Row, Shown, shown};

/// The expression the Tool opens with.
pub const DEFAULT_EXPRESSION: &str = "$.store.book[*].author";

/// The cheatsheet: each expression and what it matches.
pub const CHEATSHEET: &[(&str, &str)] = &[
    ("$", "Root object"),
    ("$.property", "Direct child property"),
    ("$.*", "All direct children"),
    ("$..property", "Recursive descent (all nested)"),
    ("$[0]", "Array element by index"),
    ("$[0,1]", "Multiple array elements"),
    ("$[0:3]", "Array slice (elements 0-2)"),
    ("$[?(@.price<10)]", "Filter expression"),
    ("$[?(@.name)]", "Existence check"),
    ("$.store.book[*].author", "All authors in store"),
];

/// What the status slot says for the engine's `message`: the message, or
/// `main`'s `errorFallback` when what was thrown says nothing.
pub fn why(message: String) -> String {
    if message.is_empty() {
        "Unexpected error during evaluation".to_owned()
    } else {
        message
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engines_message_is_said_as_it_is() {
        let message = "Expected expression after < at character 11";
        assert_eq!(why(message.to_owned()), message);
    }

    #[test]
    fn a_thrown_value_that_says_nothing_has_mains_fallback() {
        assert_eq!(why(String::new()), "Unexpected error during evaluation");
    }

    /// The sample is the store of `main`'s spec, indented by two.
    #[test]
    fn the_sample_is_mains_store() {
        let sample: serde_json::Value = serde_json::from_str(SAMPLE).unwrap();
        let books = sample["store"]["book"].as_array().unwrap();
        let authors: Vec<&str> = books.iter().filter_map(|b| b["author"].as_str()).collect();
        assert_eq!(
            authors,
            [
                "Nigel Rees",
                "Evelyn Waugh",
                "Herman Melville",
                "J. R. R. Tolkien"
            ]
        );
        assert_eq!(sample["store"]["bicycle"]["color"], "red");
        assert!(SAMPLE.starts_with("{\n  \"store\": {\n    \"bicycle\": {\n"));
        assert!(SAMPLE.ends_with("\n    ]\n  }\n}"));
    }

    /// The default expression is one of the cheatsheet's.
    #[test]
    fn the_default_expression_is_in_the_cheatsheet() {
        assert!(CHEATSHEET.iter().any(|(e, _)| *e == DEFAULT_EXPRESSION));
        assert_eq!(CHEATSHEET.len(), 10);
    }
}
