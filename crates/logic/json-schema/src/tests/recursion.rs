//! A schema that reaches itself: how often the engine walks it again at each
//! level of the data.

use serde_json::{Value, json};

use crate::budget::{LIMITS, Work, work_for};

fn work(schema: &Value, data: &Value) -> Work {
    work_for(schema, data, LIMITS)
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

/// `properties` and `patternProperties` may both select a child, so a path
/// through each is two paths to it.
#[test]
fn keys_that_may_select_the_same_child_are_two_paths() {
    let schema = json!({"definitions": {"n": {
        "properties": {"a": {"$ref": "#/definitions/n"}},
        "patternProperties": {"^a": {"$ref": "#/definitions/n"}}
    }}, "$ref": "#/definitions/n"});
    let nested = |depth: usize| (0..depth).fold(json!(1), |inner, _| json!({"a": inner}));
    assert_eq!(work(&schema, &nested(60)), Work::Refuse);
}
