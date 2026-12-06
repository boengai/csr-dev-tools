//! What `main` reads of a schema that is not the usual: nothing to read, the
//! order of the definitions, a `type` that is not a text, and what it throws.

use logic_diagram::{
    Codecs, ColumnType, DiagramCodecs, ParseResult, SequentialMinters, parse_json_schema,
};
use serde_json::{Value, json};

use super::parse;

#[test]
fn nothing_to_read_is_no_table() {
    for schema in [
        json!({}),
        json!({"definitions": {}}),
        json!({"$defs": {}}),
        json!(5),
        json!("x"),
        json!([]),
        json!({"definitions": "nope"}),
        json!({"definitions": false, "$defs": {"A": {}}}),
    ] {
        assert_eq!(parse(&schema), ParseResult::default(), "{schema}");
    }
    let fallback = json!({"definitions": null, "$defs": {"A": {}}});
    assert_eq!(parse(&fallback).tables.len(), 1);
}

#[test]
fn definitions_that_are_not_objects_are_errors_and_no_table() {
    let schema = json!({"definitions": {
        "A": {"properties": {"x": {"type": "string"}, "bad": null, "worse": "x"}},
        "B": "not an object", "C": null, "D": {"properties": {"y": {"type": "integer"}}}}});
    let result = parse(&schema);
    let names: Vec<&str> = result.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["A", "D"]);
    assert_eq!(result.tables[0].columns.len(), 1);
    let errors: Vec<(u32, &str)> = result
        .errors
        .iter()
        .map(|e| (e.line, e.message.as_str()))
        .collect();
    assert_eq!(
        errors,
        [
            (0, "Skipped definition \"B\": not a valid object"),
            (0, "Skipped definition \"C\": not a valid object"),
        ]
    );
}

#[test]
fn tables_are_laid_out_in_a_grid_after_the_filter() {
    let schema = json!({"definitions": {
        "A": {"properties": {"id": {}}}, "B": 1, "C": {"properties": {"id": {}}},
        "D": {"properties": {"id": {}}}, "E": {"properties": {"id": {}}}}});
    let result = parse(&schema);
    let at: Vec<(f64, f64)> = result
        .tables
        .iter()
        .map(|t| (t.position.x, t.position.y))
        .collect();
    let grid = logic_diagram::grid_positions(4);
    let want: Vec<(f64, f64)> = grid.iter().map(|p| (p.x, p.y)).collect();
    assert_eq!(at, want);
}

#[test]
fn whole_number_names_come_first_and_in_order() {
    let text = r#"{"definitions": {"b": {}, "10": {}, "a": {}, "2": {}, "1": {}, "01": {},
        "4294967295": {}, "4294967294": {}, "-1": {}}}"#;
    let schema: Value = serde_json::from_str(text).unwrap();
    let names: Vec<String> = parse(&schema).tables.into_iter().map(|t| t.name).collect();
    let want = [
        "1",
        "2",
        "10",
        "4294967294",
        "b",
        "a",
        "01",
        "4294967295",
        "-1",
    ];
    assert_eq!(names, want);
    let ids: Vec<String> = parse(&schema).tables.into_iter().map(|t| t.id).collect();
    assert_eq!(ids[0], "t_1");
    let list = json!({"definitions": [{}, {"properties": {"x": {}}}]});
    let names: Vec<String> = parse(&list).tables.into_iter().map(|t| t.name).collect();
    assert_eq!(names, ["0", "1"]);
}

#[test]
fn a_key_that_is_written_twice_is_read_once_at_its_first_place() {
    let text = r#"{"definitions": {"a": {"properties": {"x": {}}}, "b": {}, "a": {"properties": {"y": {}}}}}"#;
    let schema: Value = serde_json::from_str(text).unwrap();
    let result = parse(&schema);
    assert_eq!(result.tables[0].name, "a");
    assert_eq!(result.tables[0].columns[0].name, "y");
    assert_eq!(result.tables.len(), 2);
}

#[test]
fn what_main_throws_is_an_error_with_its_message() {
    let cases = [
        (
            json!(null),
            "Cannot read properties of null (reading 'definitions')",
        ),
        (
            json!({"definitions": {"A": {"required": 5}}}),
            "number 5 is not iterable (cannot read property Symbol(Symbol.iterator))",
        ),
        (
            json!({"definitions": {"A": {"required": 1.5}}}),
            "number 1.5 is not iterable (cannot read property Symbol(Symbol.iterator))",
        ),
        (
            json!({"definitions": {"A": {"required": true}}}),
            "boolean true is not iterable (cannot read property Symbol(Symbol.iterator))",
        ),
        (
            json!({"definitions": {"A": {"required": false}}}),
            "boolean false is not iterable (cannot read property Symbol(Symbol.iterator))",
        ),
        (
            json!({"definitions": {"A": {"required": {}}}}),
            "object is not iterable (cannot read property Symbol(Symbol.iterator))",
        ),
        (
            json!({"definitions": {"A": {"properties": {"p": {"$ref": 5}}}}}),
            "ref.match is not a function",
        ),
        (
            json!({"definitions": {"A": {"properties": {"p": {"type": {"toString": 1}}}}}}),
            "Cannot convert object to primitive value",
        ),
    ];
    for (schema, message) in cases {
        let error = parse_json_schema(&schema, &mut SequentialMinters::default()).unwrap_err();
        assert_eq!(error.message(), message, "{schema}");
        assert_eq!(error.to_string(), message);
        let result = DiagramCodecs.parse_json_schema(&schema, &mut SequentialMinters::default());
        assert_eq!(result.tables.len(), 0);
        let shown: Vec<(u32, String)> = result
            .errors
            .iter()
            .map(|e| (e.line, e.message.clone()))
            .collect();
        assert_eq!(shown, [(0, format!("Invalid JSON: {message}"))]);
    }
}

#[test]
fn a_type_is_looked_up_by_its_text() {
    let schema = json!({"definitions": {"A": {"properties": {
        "a": {"type": ["array", "x"]}, "b": {"type": [["integer"]]}, "c": {"type": [null]},
        "d": {"type": {}}, "e": {"type": 5}, "f": {"type": "array"}, "g": {"type": [1e21]}}}}});
    let columns = parse(&schema).tables.remove(0).columns;
    let types: Vec<ColumnType> = columns.into_iter().map(|c| c.column_type).collect();
    assert_eq!(
        types,
        [
            ColumnType::Text,
            ColumnType::Int,
            ColumnType::Text,
            ColumnType::Text,
            ColumnType::Text,
            ColumnType::Json,
            ColumnType::Text
        ]
    );
}

#[test]
fn a_ref_that_is_empty_or_zero_is_no_ref() {
    for reference in [json!(0), json!(false), json!(""), json!(null), json!(0.0)] {
        let schema = json!({"definitions": {"A": {"properties": {"p": {"$ref": reference, "type": "string"}}}}});
        let result = parse(&schema);
        let column = &result.tables[0].columns[0];
        assert!(!column.constraints.is_foreign_key, "{reference}");
        assert_eq!(column.column_type, ColumnType::Varchar);
    }
    let schema = json!({"definitions": {"A": {"properties": {"p": {"$ref": -1}}}}});
    assert!(parse_json_schema(&schema, &mut SequentialMinters::default()).is_err());
}
