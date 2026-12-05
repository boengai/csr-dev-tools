//! How much a request asks for, and what is done of it.

use serde_json::{Value, json};

use crate::budget::{LIMITS, Limits, MAX_LISTED_WORK, MAX_WORK, Work, expansion, nodes, work_for};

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
    // `{"enum":[0, … ]}` of 998 items has a thousand values.
    let schema = json!({"enum": vec![0; 998]});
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
    // Five values, and two more where the target is counted: a data of 35,715
    // values is 178,575 of work without a target and 250,005 with one.
    let data = Value::Array(vec![Value::Null; 35_714]);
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
