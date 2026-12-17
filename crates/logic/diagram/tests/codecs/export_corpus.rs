//! TypeScript and Mermaid out against `main`'s `typescript.ts` and `mermaid.ts`,
//! over `corpus/typescript.json` and `corpus/mermaid.json`.

use logic_diagram::{generate_mermaid, generate_typescript};
use serde::Deserialize;
use serde_json::Value;

use crate::rows::schema;

#[derive(Deserialize)]
struct Row {
    out: String,
    schema: Value,
}

#[derive(Deserialize)]
struct Corpus {
    generate: Vec<Row>,
}

fn replay(corpus: &str, write: impl Fn(&logic_diagram::DiagramSchema) -> String) {
    let corpus: Corpus = serde_json::from_str(corpus).unwrap();
    assert!(corpus.generate.len() > 250);
    for row in corpus.generate {
        assert_eq!(write(&schema(&row.schema)), row.out, "{}", row.schema);
    }
}

#[test]
fn a_schema_is_written_as_typescript_as_main_writes_it() {
    replay(include_str!("corpus/typescript.json"), generate_typescript);
}

#[test]
fn a_schema_is_written_as_mermaid_as_main_writes_it() {
    replay(include_str!("corpus/mermaid.json"), generate_mermaid);
}
