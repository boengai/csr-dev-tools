//! JSON written as XML: what `main`'s `parsers` package answers for each form.

use super::{json_to_xml_text, to_xml};

#[test]
fn each_key_of_the_root_is_an_element_in_key_order() {
    assert_eq!(
        to_xml("{\"root\":{\"name\":\"John\",\"age\":30}}"),
        "<root>\n  <name>John</name>\n  <age>30</age>\n</root>\n"
    );
    assert_eq!(
        to_xml("{\"a\":1,\"b\":{\"c\":[1,{\"d\":2}]}}"),
        "<a>1</a>\n<b>\n  <c>1</c>\n  <c>\n    <d>2</d>\n  </c>\n</b>\n"
    );
}

#[test]
fn at_underscore_keys_are_attributes_and_hash_text_is_the_text() {
    assert_eq!(
        to_xml("{\"a\":{\"@_x\":1,\"#text\":\"t\"}}"),
        "<a x=\"1\">t</a>\n"
    );
    assert_eq!(
        to_xml("{\"a\":{\"@_x\":1,\"b\":2,\"#text\":\"t\"}}"),
        "<a x=\"1\">\n  <b>2</b>\n  t\n</a>\n"
    );
    assert_eq!(to_xml("{\"a\":{\"@_x\":null}}"), "<a x=\"null\"/>\n");
}

#[test]
fn an_array_is_one_element_per_item_and_nested_arrays_are_flattened() {
    assert_eq!(to_xml("{\"a\":[1,2,3]}"), "<a>1</a>\n<a>2</a>\n<a>3</a>\n");
    assert_eq!(
        to_xml("{\"a\":[{\"b\":1},{\"b\":2}]}"),
        "<a>\n  <b>1</b>\n</a>\n<a>\n  <b>2</b>\n</a>\n"
    );
    assert_eq!(
        to_xml("{\"a\":[[1,2],[3]]}"),
        "<a>1</a>\n<a>2</a>\n<a>3</a>\n"
    );
}

#[test]
fn an_empty_array_is_nothing_and_an_empty_object_is_a_closed_element() {
    assert_eq!(to_xml("{\"a\":[]}"), "");
    assert_eq!(to_xml("{\"a\":{}}"), "<a/>\n");
    assert_eq!(to_xml("{\"a\":{\"b\":{}}}"), "<a>\n  <b/>\n</a>\n");
}

#[test]
fn null_is_an_empty_element_and_true_is_its_name() {
    assert_eq!(to_xml("{\"a\":null,\"b\":true}"), "<a></a>\n<b>true</b>\n");
}

#[test]
fn text_and_attribute_values_have_the_five_entities_escaped() {
    assert_eq!(
        to_xml("{\"a\":\"<&>\\\"'\"}"),
        "<a>&lt;&amp;&gt;&quot;&apos;</a>\n"
    );
}

#[test]
fn hash_text_is_written_as_it_is() {
    // `main` escapes the other text and not this one.
    assert_eq!(to_xml("{\"a\":{\"#text\":\"<&>\"}}"), "<a><&></a>\n");
    assert_eq!(to_xml("{\"a\":{\"#text\":[1,2]}}"), "<a>[1,2]</a>\n");
}

#[test]
fn numbers_are_written_as_serde_json_writes_them() {
    assert_eq!(to_xml("{\"a\":1e2}"), "<a>100.0</a>\n");
    assert_eq!(to_xml("{\"a\":1.50}"), "<a>1.5</a>\n");
    assert_eq!(
        to_xml("{\"a\":18446744073709551616}"),
        "<a>1.8446744073709552e+19</a>\n"
    );
}

#[test]
fn a_key_is_the_element_name_whatever_it_is() {
    // `main` checks no name, so a key that is no XML name is written as it is.
    assert_eq!(to_xml("{\"a b\":1}"), "<a b>1</a b>\n");
    assert_eq!(to_xml("{\"1\":1}"), "<1>1</1>\n");
    assert_eq!(to_xml("{\"\":1}"), "<>1</>\n");
    assert_eq!(to_xml("{\"é\":\"日本語\"}"), "<é>日本語</é>\n");
}

#[test]
fn a_root_that_is_not_an_object_writes_nothing() {
    assert_eq!(to_xml("[1,2]"), "");
    assert_eq!(to_xml("\"x\""), "");
}

#[test]
fn what_is_not_json_is_narrated_as_main_narrates_it() {
    assert_eq!(
        json_to_xml_text("{\"a\":1,}").unwrap_err(),
        "Invalid JSON: trailing comma at line 1 column 8"
    );
}
