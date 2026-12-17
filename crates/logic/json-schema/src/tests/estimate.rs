//! The pieces of the work estimate, each held to its count.

use serde_json::{Value, json};

use crate::budget::{LIMITS, Work, work_for};
use crate::measure::{expansion, expansion_within};
use crate::resolve::percent_decoded;
use crate::scan::{depth, mentions, nodes};

/// `{"a": {"a": … leaf}}`, `depth` objects deep.
fn objects(depth: usize, leaf: Value) -> Value {
    (0..depth).fold(leaf, |inner, _| json!({ "a": inner }))
}

/// `[[ … leaf]]`, `depth` arrays deep.
fn arrays(depth: usize, leaf: Value) -> Value {
    (0..depth).fold(leaf, |inner, _| json!([inner]))
}

#[test]
fn the_count_gives_up_past_the_values_it_may_visit() {
    let schema = json!({"a": 1, "b": 2});
    assert_eq!(expansion_within(&schema, 3), 3);
    assert_eq!(expansion_within(&schema, 2), u64::MAX);
}

#[test]
fn a_schema_may_nest_a_thousand_levels_in_the_count_and_not_more() {
    assert_eq!(expansion(&objects(1_000, json!(1))), 1_001);
    assert_eq!(expansion(&objects(1_001, json!(1))), u64::MAX);
    assert_eq!(expansion(&arrays(1_000, json!(1))), 1_001);
    assert_eq!(expansion(&arrays(1_001, json!(1))), u64::MAX);
}

/// A reference by the schema's own `$id`, in full or relative, is followed; one
/// by another document's is not.
#[test]
fn a_ref_by_the_schemas_own_id_is_followed() {
    let by = |reference: &str| {
        json!({"$id": "http://example.com/root.json", "definitions": {"a": {"type": "x"}},
            "properties": {"p": {"$ref": reference}}})
    };
    // Root, `$id`, definitions, properties, p and the reference are six values,
    // and the target is two more.
    assert_eq!(
        expansion(&by("http://example.com/root.json#/definitions/a")),
        8
    );
    assert_eq!(expansion(&by("root.json#/definitions/a")), 8);
    assert_eq!(
        expansion(&by("http://example.com/other.json#/definitions/a")),
        6
    );
    assert_eq!(expansion(&by("oot.json#/definitions/a")), 6);
}

#[test]
fn an_anchor_inside_a_list_is_followed() {
    let schema = json!({"allOf": [{"$anchor": "a"}], "properties": {"p": {"$ref": "#a"}}});
    assert_eq!(expansion(&schema), 9);
}

#[test]
fn a_subschemas_id_names_it_whole_or_after_a_slash() {
    let by = |reference: &str| {
        json!({"definitions": {"a": {"$id": "http://example.com/dir/a.json"}},
            "properties": {"p": {"$ref": reference}}})
    };
    let found = expansion(&by("http://example.com/dir/a.json"));
    assert_eq!(expansion(&by("a.json")), found);
    assert_eq!(expansion(&by("dir/a.json")), found);
    assert_eq!(found, expansion(&by("elsewhere.json")) + 2);
    assert_eq!(expansion(&by("ir/a.json")), found - 2);
}

#[test]
fn a_meta_schema_is_a_thousand_values() {
    assert_eq!(
        expansion(&json!({"$ref": "http://json-schema.org/draft-07/schema#"})),
        1_002
    );
    assert_eq!(
        expansion(&json!({"$ref": "https://json-schema.org/draft/2020-12/schema"})),
        1_002
    );
    assert_eq!(expansion(&json!({"$ref": "http://example.com/schema"})), 2);
}

#[test]
fn a_pointer_may_be_percent_escaped() {
    let schema =
        json!({"definitions": {"a b": {"type": "x"}}, "other": {"$ref": "#/definitions/a%20b"}});
    assert_eq!(expansion(&schema), 6);
    assert_eq!(percent_decoded("a%20b%2Fc%zz%4%"), "a b/c%zz%4%");
    assert_eq!(percent_decoded("plain"), "plain");
    assert_eq!(percent_decoded("%+1%-1"), "%+1%-1");
    assert_eq!(percent_decoded("%C3%A9"), "é");
}

/// One path back through `allOf` and one through `anyOf` lead to the same
/// child.
#[test]
fn paths_through_different_applicators_are_paths_to_the_same_child() {
    let branch = json!({"properties": {"a": {"$ref": "#/definitions/n"}}});
    let schema = json!({"definitions": {"n": {"allOf": [branch.clone()], "anyOf": [branch]}},
        "$ref": "#/definitions/n"});
    let data = objects(60, json!(1));
    assert_eq!(work_for(&schema, &data, LIMITS), Work::Refuse);
}

/// A single path through a key that may overlap is one path.
#[test]
fn one_path_through_a_key_that_may_overlap_is_one_path() {
    let schema = json!({"definitions": {"n": {"patternProperties": {"^a": {"$ref": "#/definitions/n"}}}},
        "$ref": "#/definitions/n"});
    assert_eq!(
        work_for(&schema, &objects(60, json!(1)), LIMITS),
        Work::List
    );
}

/// What a target is worth is used again where it is used again, at the depth
/// it is used at.
#[test]
fn a_target_used_again_deep_is_checked_against_the_depth_there() {
    let schema = |links: usize, levels: usize| {
        let mut definitions = serde_json::Map::new();
        for n in 0..links {
            definitions.insert(
                format!("d{n}"),
                json!({"$ref": format!("#/definitions/d{}", n + 1)}),
            );
        }
        definitions.insert(format!("d{links}"), json!({"type": "x"}));
        let deep = (0..levels).fold(
            json!({"$ref": "#/definitions/d0"}),
            |inner, _| json!({"not": inner}),
        );
        json!({"definitions": definitions, "allOf": [{"$ref": "#/definitions/d0"}], "not": deep})
    };
    //
    let finite = |levels: usize| expansion(&schema(50, levels)) != u64::MAX;
    assert!(finite(PROBE - 1));
    assert!(!finite(PROBE));
}

/// Where the second use, 51 levels of target below it, passes depth 1,000.
const PROBE: usize = 948;

#[test]
fn a_documents_depth_counts_arrays_and_objects_alike() {
    assert_eq!(depth(&json!(1)), 1);
    assert_eq!(depth(&arrays(2, json!(1))), 3);
    assert_eq!(depth(&objects(3, json!(1))), 4);
    assert_eq!(depth(&json!({"a": [{"b": [1]}], "c": 2})), 5);
}

#[test]
fn a_documents_nodes_include_the_items_of_its_arrays() {
    assert_eq!(nodes(&json!([1, [2, 3], {"a": 4}])), 7);
    let long_name = "n".repeat(16);
    assert_eq!(nodes(&json!({ long_name: "s".repeat(24) })), 1 + 2 + 1 + 3);
}

#[test]
fn a_keyword_is_found_inside_a_list_as_well_as_a_member() {
    let names = ["oneOf"];
    assert!(mentions(&json!({"allOf": [{"oneOf": []}]}), &names));
    assert!(mentions(&json!([[{"oneOf": 1}]]), &names));
    assert!(!mentions(
        &json!({"allOf": [{"anyOf": []}], "x": [1, "oneOf"]}),
        &names
    ));
}
