//! DBML in and out against `main`'s `dbml.ts`, over `corpus/dbml.json`.

use logic_diagram::{SequentialMinters, generate_dbml, parse_dbml};
use serde::Deserialize;
use serde_json::Value;

use crate::rows::{parsed, schema};

#[derive(Deserialize)]
struct Parse {
    dbml: String,
    out: Value,
}

#[derive(Deserialize)]
struct Generate {
    out: String,
    schema: Value,
}

#[derive(Deserialize)]
struct Corpus {
    generate: Vec<Generate>,
    parse: Vec<Parse>,
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!("corpus/dbml.json")).unwrap()
}

#[test]
fn dbml_is_read_as_main_reads_it() {
    let corpus = corpus();
    assert!(corpus.parse.len() > 1000);
    for row in corpus.parse {
        let ours = parse_dbml(&row.dbml, &mut SequentialMinters::default());
        assert_eq!(parsed(&ours), row.out, "{:?}", row.dbml);
    }
}

#[test]
fn a_schema_is_written_as_dbml_as_main_writes_it() {
    let corpus = corpus();
    assert!(corpus.generate.len() > 240);
    for row in corpus.generate {
        assert_eq!(
            generate_dbml(&schema(&row.schema)),
            row.out,
            "{}",
            row.schema
        );
    }
}
