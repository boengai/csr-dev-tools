//! `importFromJsonSchema` with the real parser: what it makes of a schema that
//! throws, and of one that is merged in.

use logic_diagram::operations::import::import_from_json_schema;
use logic_diagram::{DiagramCodecs, DiagramDocument, IdMinters, SequentialMinters};

use crate::documents::related_tables;

fn import(
    doc: &DiagramDocument,
    text: &str,
    merge: bool,
) -> (Option<DiagramDocument>, usize, String) {
    let (next, result) = import_from_json_schema(
        doc,
        text,
        &DiagramCodecs,
        &mut SequentialMinters::default(),
        merge,
    );
    let errors: Vec<String> = result
        .errors
        .iter()
        .map(|e| format!("{}:{}", e.line, e.message))
        .collect();
    (next, result.table_count, errors.join("|"))
}

#[test]
fn a_schema_the_parser_throws_on_is_invalid_json_with_what_was_thrown() {
    let doc = related_tables();
    let cases = [
        (
            "null",
            "0:Invalid JSON: Cannot read properties of null (reading 'definitions')",
        ),
        (
            r#"{"definitions":{"A":{"required":5}}}"#,
            "0:Invalid JSON: number 5 is not iterable (cannot read property Symbol(Symbol.iterator))",
        ),
        (
            r#"{"definitions":{"A":{"properties":{"p":{"$ref":true}}}}}"#,
            "0:Invalid JSON: ref.match is not a function",
        ),
    ];
    for (text, errors) in cases {
        assert_eq!(
            import(&doc, text, false),
            (None, 0, errors.to_owned()),
            "{text}"
        );
    }
}

#[test]
fn a_definition_that_is_no_object_is_an_error_beside_the_tables() {
    let text = r#"{"definitions":{"A":{"properties":{"id":{"type":"integer"}}},"B":3}}"#;
    let (next, count, errors) = import(&DiagramDocument::default(), text, false);
    assert_eq!(next.unwrap().tables.len(), 1);
    assert_eq!(count, 1);
    assert_eq!(errors, "0:Skipped definition \"B\": not a valid object");
}

#[test]
fn a_schema_merged_in_is_added_to_the_tables() {
    let doc = related_tables();
    let before = doc.tables.len();
    let text = r#"{"$defs":{"Tag":{"properties":{"id":{"type":"integer"}}}}}"#;
    let mut minters = SequentialMinters::default();
    for _ in 0..before {
        minters.table();
    }
    let (next, result) = import_from_json_schema(&doc, text, &DiagramCodecs, &mut minters, true);
    assert_eq!((result.table_count, result.errors.len()), (1, 0));
    assert_eq!(next.unwrap().tables.len(), before + 1);
}
