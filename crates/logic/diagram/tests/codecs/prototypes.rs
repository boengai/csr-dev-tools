//! A type or a kind named like a property of `Object.prototype`. `main` looks
//! types and kinds up in plain objects, which have those properties: a column
//! of type `constructor` is written as `Object`'s source, a kind `toString` as
//! `toString`'s. Here they are types and kinds that are not known, as any other
//! unknown one is. `corpus/*.json` hold what `main` writes, so that the two are
//! side by side.

use logic_diagram::{
    ColumnType, DiagramSchema, RelationKind, SequentialMinters, generate_dbml, generate_mermaid,
    generate_typescript, parse_dbml, parse_json_schema,
};
use serde_json::{Value, json};

use crate::build::{column, plain, relation, table};

const NAMES: [&str; 8] = [
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__proto__",
];

fn schema_with(name: &str) -> DiagramSchema {
    let column_type = ColumnType::Other(name.to_owned());
    let one = |id: &str| table(id, id, vec![column("c", "c", column_type.clone(), plain)]);
    DiagramSchema {
        tables: vec![one("a"), one("b")],
        relationships: vec![relation(
            "r",
            RelationKind::Other(name.to_owned()),
            ("a", "c"),
            ("b", "c"),
        )],
    }
}

fn corpus(text: &str) -> Vec<Value> {
    let all: Value = serde_json::from_str(text).unwrap();
    all["prototypes"].as_array().unwrap().clone()
}

#[test]
fn main_writes_the_source_of_the_function_and_this_crate_the_unknown_type() {
    let typescript = corpus(include_str!("corpus/typescript.json"));
    let mermaid = corpus(include_str!("corpus/mermaid.json"));
    let dbml = corpus(include_str!("corpus/dbml.json"));
    assert_eq!(typescript.len(), NAMES.len());
    for (at, name) in NAMES.iter().enumerate() {
        let schema = schema_with(name);
        let main = typescript[at]["out"].as_str().unwrap();
        assert!(!main.contains("undefined"), "main: {main}");
        assert_eq!(
            generate_typescript(&schema),
            "export type A = {\n  c: undefined | null\n}\n\nexport type B = {\n  c: undefined | null\n}"
        );
        let main = mermaid[at]["out"].as_str().unwrap();
        assert!(!main.contains("undefined"), "main: {main}");
        let ours = generate_mermaid(&schema);
        let lowered = name.to_lowercase();
        let want = format!(
            "erDiagram\n  A {{\n    {lowered} c\n  }}\n  B {{\n    {lowered} c\n  }}\n  A undefined B : \"has\""
        );
        assert_eq!(ours, want);
        assert!(dbml[at]["out"].as_str().is_some());
        let ours = generate_dbml(&schema);
        assert!(ours.contains(&format!("  c {lowered} [null]")));
        assert!(ours.contains("Ref: a.c undefined b.c"), "{ours}");
    }
}

#[test]
fn main_reads_a_dbml_type_named_constructor_or_proto_as_a_type_and_this_crate_does_not() {
    let rows = corpus(include_str!("corpus/dbml.json"));
    for (at, name) in NAMES.iter().enumerate() {
        let text = format!("Table t {{\n  c {name}\n}}");
        let ours = parse_dbml(&text, &mut SequentialMinters::default());
        let main = &rows[at]["reads"];
        if *name == "constructor" || *name == "__proto__" {
            assert_eq!(main["errors"], json!([]), "main reads {name} as a type");
            assert_eq!(ours.errors.len(), 1);
            assert!(ours.errors[0].message.starts_with("Unknown type"));
        } else {
            assert!(main.is_null());
        }
    }
}

#[test]
fn main_makes_a_json_type_named_like_a_property_a_function_and_this_crate_text() {
    let rows = corpus(include_str!("corpus/json-schema.json"));
    for (at, name) in NAMES.iter().enumerate() {
        let kind = if *name == "__proto__" {
            "object"
        } else {
            "function"
        };
        assert_eq!(rows[at]["types"], json!([[kind]]), "{name}");
        let schema = json!({"definitions": {"A": {"properties": {"p": {"type": name}}}}});
        let result = parse_json_schema(&schema, &mut SequentialMinters::default()).unwrap();
        assert_eq!(result.tables[0].columns[0].column_type, ColumnType::Text);
    }
}
