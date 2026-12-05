//! How much a request asks for, and what is done of it.

use serde_json::{Value, json};

use crate::budget::{LIMITS, Limits, MAX_LISTED_WORK, MAX_WORK, Work, work_for};
use crate::measure::expansion;
use crate::scan::nodes;

fn work(schema: &Value, data: &Value) -> Work {
    work_for(schema, data, LIMITS)
}

/// Limits small enough that a request of a few values reaches them.
const SMALL: Limits = Limits {
    listed: 10,
    most: 100,
};

#[test]
fn the_limits_are_what_the_page_does() {
    assert_eq!((LIMITS.listed, LIMITS.most), (MAX_LISTED_WORK, MAX_WORK));
}

/// A value, and every member and item below it, is one node.
#[test]
fn every_value_of_a_document_is_a_node() {
    assert_eq!(nodes(&json!(null)), 1);
    assert_eq!(nodes(&json!([1, 2])), 3);
    assert_eq!(nodes(&json!({"a": [1, 2], "b": {"c": null}})), 6);
    assert_eq!(expansion(&json!({"a": [1, 2], "b": {"c": null}})), 6);
}

#[test]
fn the_work_is_cut_at_the_limits_it_is_given() {
    // Three values of schema, so n data values are 3n of work.
    let schema = json!({"items": {"type": "x"}});
    let data = |nodes: usize| Value::Array(vec![Value::Null; nodes - 1]);
    let at = |nodes: usize| work_for(&schema, &data(nodes), SMALL);
    assert_eq!(at(3), Work::List); // 9
    assert_eq!(at(4), Work::First); // 12
    assert_eq!(at(33), Work::First); // 99
    assert_eq!(at(34), Work::Refuse); // 102
}

#[test]
fn a_small_request_is_listed() {
    assert_eq!(work(&json!({"type":"string"}), &json!("x")), Work::List);
}

/// The nodes of a schema and of its data are counted, and their product is the
/// worst case.
#[test]
fn the_work_is_the_schema_nodes_times_the_data_nodes() {
    // `{"required":["a", … ]}` of 998 items has a thousand values.
    let schema = json!({"required": vec!["a"; 998]});
    let at = |nodes: u64| Value::Array(vec![Value::Null; usize::try_from(nodes - 1).unwrap()]);
    let listed = MAX_LISTED_WORK / 1_000;
    assert_eq!(work(&schema, &at(listed)), Work::List);
    assert_eq!(work(&schema, &at(listed + 1)), Work::First);
    let first = MAX_WORK / 1_000;
    assert_eq!(work(&schema, &at(first)), Work::First);
    assert_eq!(work(&schema, &at(first + 1)), Work::Refuse);
}

/// A target counts where it is used, once for each use.
#[test]
fn a_ref_counts_its_target_where_it_is_used() {
    let schema = |uses: &[&str]| {
        let properties: serde_json::Map<String, Value> = uses
            .iter()
            .map(|name| ((*name).to_owned(), json!({"$ref": "#/definitions/a"})))
            .collect();
        json!({"definitions": {"a": {"type": "x"}}, "properties": properties})
    };
    // Seven values around the uses, two in the target, and four in each use
    // after the first: nine for one use, thirteen for two.
    let data = Value::Array(vec![Value::Null; 24_999]);
    assert_eq!(work(&schema(&["p"]), &data), Work::List);
    assert_eq!(work(&schema(&["p", "q"]), &data), Work::First);
}

#[test]
fn a_ref_into_the_root_and_a_ref_to_nowhere_are_counted() {
    let data = json!(1);
    assert_eq!(work(&json!({"$ref": "#"}), &data), Work::List);
    assert_eq!(work(&json!({"$ref": "#/nowhere"}), &data), Work::List);
    assert_eq!(
        work(&json!({"$ref": "http://example.com/x"}), &data),
        Work::List
    );
}

#[test]
fn a_chain_of_refs_past_the_depth_it_expands_is_refused() {
    let chain = |links: usize| {
        let mut definitions = serde_json::Map::new();
        for n in 0..links {
            definitions.insert(
                format!("d{n}"),
                json!({"$ref": format!("#/definitions/d{}", n + 1)}),
            );
        }
        definitions.insert(format!("d{links}"), json!({"type": "string"}));
        json!({"definitions": definitions, "$ref": "#/definitions/d0"})
    };
    assert_eq!(work(&chain(100), &json!(1)), Work::List);
    assert_eq!(work(&chain(2_000), &json!(1)), Work::Refuse);
}

#[test]
fn every_ref_keyword_is_followed() {
    // Three values, and two more where the target is counted: a data of 60,000
    // values is 180,000 of work without a target and 300,000 with one.
    let data = Value::Array(vec![Value::Null; 59_999]);
    let plain = json!({"definitions": {"a": {"type": "x"}}, "other": "#/definitions/a"});
    assert_eq!(work(&plain, &data), Work::List);
    for keyword in ["$ref", "$dynamicRef", "$recursiveRef"] {
        let schema = json!({"definitions": {"a": {"type": "x"}}, keyword: "#/definitions/a"});
        assert_eq!(work(&schema, &data), Work::First, "{keyword}");
    }
}

/// A definition that refers to the next one twice, forty times over, is 2⁴⁰
/// walks of a value that conforms: it is refused without being run, which these
/// tests do not do either (so no change to the count can make them hang).
#[test]
fn a_ref_that_fans_out_is_refused_before_it_runs() {
    let mut definitions = serde_json::Map::new();
    for n in 0..40 {
        let next = json!({"$ref": format!("#/definitions/d{}", n + 1)});
        definitions.insert(format!("d{n}"), json!({"allOf": [next.clone(), next]}));
    }
    definitions.insert("d40".to_owned(), json!({"type": "string"}));
    let schema = json!({"definitions": definitions, "$ref": "#/definitions/d0"});
    assert_eq!(work(&schema, &json!("x")), Work::Refuse);
    assert_eq!(work(&schema, &json!(1)), Work::Refuse);
}

/// The same fan-out ten levels deep is 2¹⁰ walks, which is nothing.
#[test]
fn a_ref_that_fans_out_a_little_is_run() {
    let mut definitions = serde_json::Map::new();
    for n in 0..10 {
        let next = json!({"$ref": format!("#/definitions/d{}", n + 1)});
        definitions.insert(format!("d{n}"), json!({"allOf": [next.clone(), next]}));
    }
    definitions.insert("d10".to_owned(), json!({"type": "string"}));
    let schema = json!({"definitions": definitions, "$ref": "#/definitions/d0"});
    assert_eq!(work(&schema, &json!("x")), Work::List);
}

/// A `$ref` by an anchor or by the `$id` of a subschema is followed, so what it
/// reaches is counted where it is used.
#[test]
fn a_ref_by_a_name_counts_its_target() {
    // Five values of schema without the reference, seven with it: 40,000
    // values of data are 200,000 of work for the first and 280,000 for the
    // second.
    let data = Value::Array(vec![Value::Null; 39_999]);
    let target = |reference: &str, name: Value| json!({"definitions": {"a": name}, "properties": {"p": {"$ref": reference}}});
    let by_name = target("#a", json!({"$anchor": "a"}));
    let by_id = target(
        "http://example.com/a",
        json!({"$id": "http://example.com/a"}),
    );
    let by_relative_id = target("a", json!({"$id": "http://example.com/a"}));
    let plain = json!({"definitions": {"a": {"$anchor": "a"}}, "properties": {"p": {"type": "x"}}});
    assert_eq!(work(&plain, &data), Work::List);
    for schema in [by_name, by_id, by_relative_id] {
        assert_eq!(work(&schema, &data), Work::First, "{schema}");
    }
}

/// What a target is worth is kept with how deep it goes, so a chain that
/// reaches a target counted before it is as deep as one that does not.
#[test]
fn a_target_counted_before_keeps_its_depth() {
    let mut definitions = serde_json::Map::new();
    for n in 0..1_000 {
        definitions.insert(
            format!("d{n}"),
            json!({"$ref": format!("#/definitions/d{}", n + 1)}),
        );
    }
    definitions.insert("d1000".to_owned(), json!({"type": "string"}));
    let schema = json!({
        "allOf": [{"$ref": "#/definitions/d600"}, {"$ref": "#/definitions/d0"}],
        "definitions": definitions
    });
    assert_eq!(work(&schema, &json!(1)), Work::Refuse);
}

/// A string is read whole by each pattern that reaches it.
#[test]
fn a_long_string_is_more_than_one_node() {
    let schema = json!({"pattern": "a"});
    assert_eq!(work(&schema, &json!("x".repeat(100))), Work::List);
    assert_eq!(work(&schema, &json!("x".repeat(1_000_000))), Work::First);
}

/// A `$ref` in an example, a constant or an enum is data, not a reference.
#[test]
fn a_ref_in_a_literal_is_not_followed() {
    let refs = vec![json!({"$ref": "#"}); 5];
    let schema = json!({"type": "object", "examples": refs, "default": {"$ref": "#"}, "properties": {"enum": {"type": "string"}}});
    let nested = (0..60).fold(json!(1), |inner, _| json!({"a": inner}));
    assert_eq!(work(&schema, &nested), Work::List);
}

/// A property named like a keyword is a property: what it holds is a schema.
#[test]
fn a_property_named_like_a_keyword_is_a_property() {
    let schema = json!({"properties": {"properties": {"$ref": "#/definitions/a"}},
        "definitions": {"a": {"type": "x"}}});
    // Seven values of schema with the reference followed, five without: 40,000
    // values of data are 280,000 of work or 200,000.
    let data = Value::Array(vec![Value::Null; 39_999]);
    assert_eq!(work(&schema, &data), Work::First);
}

/// Definitions nothing refers to are not checked, and data in the schema is
/// not either.
#[test]
fn what_is_not_checked_is_not_counted() {
    let unused = json!({"definitions": {"a": {"$ref": "#/definitions/b"}, "b": {"allOf": [{"$ref": "#/definitions/a"}]}},
        "examples": [{"x": "y".repeat(100_000)}]});
    assert_eq!(expansion(&unused), 1 + 1 + 1);
}

/// A reference may spell a name with percent escapes.
#[test]
fn a_ref_with_percent_escapes_is_followed() {
    let schema =
        json!({"definitions": {"a b": {"type": "x"}}, "other": {"$ref": "#/definitions/a%20b"}});
    let plain =
        json!({"definitions": {"a b": {"type": "x"}}, "other": {"x": "#/definitions/a%20b"}});
    assert!(expansion(&schema) > expansion(&plain));
}

/// A name is read whole by the keywords that check names.
#[test]
fn a_long_property_name_is_more_than_one_node() {
    let schema = json!({"propertyNames": {"pattern": "a"}});
    let data = |name: usize| json!({ "k".repeat(name): 1 });
    assert_eq!(work(&schema, &data(10)), Work::List);
    assert_eq!(work(&schema, &data(1_500_000)), Work::First);
}
