//! JSON Schema in against `main`'s `json-schema.ts`, over `corpus/json-schema.json`:
//! the text of a schema, parsed here as `JSON.parse` does, and what `main` made
//! of it, or the `TypeError` that it threw.

use logic_diagram::{SequentialMinters, parse_json_schema};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::rows::parsed;

#[derive(Deserialize)]
struct Row {
    out: Value,
    text: String,
}

#[derive(Deserialize)]
struct Corpus {
    parse: Vec<Row>,
}

#[test]
fn a_schema_is_read_as_main_reads_it() {
    let corpus: Corpus = serde_json::from_str(include_str!("corpus/json-schema.json")).unwrap();
    assert!(corpus.parse.len() > 690);
    let mut threw = 0;
    for row in corpus.parse {
        let schema: Value = serde_json::from_str(&row.text).unwrap();
        let ours = match parse_json_schema(&schema, &mut SequentialMinters::default()) {
            Ok(result) => parsed(&result),
            Err(error) => json!({"threw": format!("TypeError: {error}")}),
        };
        threw += usize::from(ours.get("threw").is_some());
        assert_eq!(ours, row.out, "{}", row.text);
    }
    assert!(threw > 40, "the rows where main throws");
}
