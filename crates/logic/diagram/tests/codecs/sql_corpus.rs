//! SQL in and out against `main`'s `sql.ts`, over `corpus/sql.json`.

use logic_diagram::{
    ColumnType, SequentialMinters, generate_create_table, generate_foreign_keys, generate_sql,
    map_column_type, parse_sql_ddl,
};
use serde::Deserialize;
use serde_json::Value;

use crate::rows::{DIALECTS, dialect, parsed, schema};

#[derive(Deserialize)]
struct Parse {
    dialect: String,
    out: Value,
    sql: String,
}

#[derive(Deserialize)]
struct Generate {
    create: Value,
    keys: Value,
    schema: Value,
    sql: Value,
}

#[derive(Deserialize)]
struct TypeRow {
    dialect: String,
    out: String,
    #[serde(rename = "type")]
    sql_type: String,
}

#[derive(Deserialize)]
struct Corpus {
    generate: Vec<Generate>,
    parse: Vec<Parse>,
    types: Vec<TypeRow>,
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!("corpus/sql.json")).unwrap()
}

#[test]
fn sql_text_is_read_as_main_reads_it() {
    let corpus = corpus();
    assert!(corpus.parse.len() > 800);
    let mut read = 0;
    for row in corpus.parse {
        if row.out.get("threw").is_some() {
            // `main` fills its stack: the rows of `differences`.
            continue;
        }
        let mut minters = SequentialMinters::default();
        let ours = parse_sql_ddl(&row.sql, dialect(&row.dialect), &mut minters);
        assert_eq!(parsed(&ours), row.out, "{} {:?}", row.dialect, row.sql);
        read += 1;
    }
    assert!(read > 800);
}

#[test]
fn a_schema_is_written_as_sql_as_main_writes_it() {
    let corpus = corpus();
    assert!(corpus.generate.len() > 220);
    for row in corpus.generate {
        let schema = schema(&row.schema);
        for name in DIALECTS {
            let dialect = dialect(name);
            assert_eq!(
                Value::from(generate_sql(&schema, dialect)),
                row.sql[name],
                "{name} {}",
                row.schema
            );
            let create: Vec<String> = schema
                .tables
                .iter()
                .map(|t| generate_create_table(t, dialect))
                .collect();
            assert_eq!(
                Value::from(create),
                row.create[name],
                "{name} {}",
                row.schema
            );
            let keys = generate_foreign_keys(&schema.relationships, &schema.tables, dialect);
            assert_eq!(Value::from(keys), row.keys[name], "{name} {}", row.schema);
        }
    }
}

#[test]
fn a_type_is_written_as_main_writes_it() {
    let corpus = corpus();
    assert_eq!(corpus.types.len(), 60);
    for row in corpus.types {
        let ours = map_column_type(&ColumnType::from_text(&row.sql_type), dialect(&row.dialect));
        assert_eq!(ours, row.out, "{} {:?}", row.dialect, row.sql_type);
    }
}
