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

/// A `$ref` by an anchor or by the `$id` of a subschema is followed, so what it
/// reaches is counted where it is used.
#[test]
fn a_ref_by_a_name_counts_its_target() {
    // Seven values of schema without the reference, nine with it: 27,778
    // values of data are 194,446 of work for the first and 250,002 for the
    // second.
    let data = Value::Array(vec![Value::Null; 27_777]);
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

/// A definition that reaches itself by two paths is walked twice as often at
/// each level of the data, which is 2ⁿ for data n levels deep.
#[test]
fn a_definition_that_reaches_itself_twice_is_walked_twice_as_often_each_level() {
    let nested = |depth: usize| (0..depth).fold(json!(1), |inner, _| json!({"a": inner}));
    let twice = json!({"definitions": {"n": {"anyOf": [
        {"properties": {"a": {"$ref": "#/definitions/n"}}},
        {"properties": {"a": {"$ref": "#/definitions/n"}}}
    ]}}, "$ref": "#/definitions/n"});
    let once = json!({"definitions": {"n": {"anyOf": [
        {"properties": {"a": {"$ref": "#/definitions/n"}}},
        true
    ]}}, "$ref": "#/definitions/n"});
    assert_eq!(work(&twice, &nested(5)), Work::List);
    assert_eq!(work(&twice, &nested(60)), Work::Refuse);
    assert_eq!(work(&once, &nested(100)), Work::List);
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

/// `left` and `right` are different children: each value is checked once, so
/// a tree of either is listed however deep it is, and only two paths to the
/// same child are walked twice as often.
#[test]
fn a_tree_schema_is_not_walked_twice_as_often_each_level() {
    let tree = json!({"definitions": {"node": {"properties": {
        "left": {"$ref": "#/definitions/node"},
        "right": {"$ref": "#/definitions/node"}
    }}}, "$ref": "#/definitions/node"});
    let nested = |depth: usize| (0..depth).fold(json!(1), |inner, _| json!({"left": inner}));
    assert_eq!(work(&tree, &nested(100)), Work::List);
}

/// Two branches that each reach a definition that reaches the first again are
/// two paths to the same child.
#[test]
fn two_branches_through_a_shared_definition_are_two_paths() {
    let schema = json!({"definitions": {
        "a": {"anyOf": [{"$ref": "#/definitions/b"}, {"$ref": "#/definitions/b"}]},
        "b": {"properties": {"x": {"$ref": "#/definitions/a"}}}
    }, "$ref": "#/definitions/a"});
    let nested = |depth: usize| (0..depth).fold(json!(1), |inner, _| json!({"x": inner}));
    assert_eq!(work(&schema, &nested(5)), Work::List);
    assert_eq!(work(&schema, &nested(60)), Work::Refuse);
}

/// A `$ref` in an example, a constant or an enum is data, not a reference.
#[test]
fn a_ref_in_a_literal_is_not_followed() {
    let refs = vec![json!({"$ref": "#"}); 5];
    let schema = json!({"type": "object", "examples": refs, "default": {"$ref": "#"}, "properties": {"enum": {"type": "string"}}});
    let nested = (0..60).fold(json!(1), |inner, _| json!({"a": inner}));
    assert_eq!(work(&schema, &nested), Work::List);
}
