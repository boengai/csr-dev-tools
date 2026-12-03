//! XML read as JSON: what `main`'s `parsers` package answers for each form.

use super::{to_json, xml_to_json_text};

fn pretty(lines: &[&str]) -> String {
    lines.join("\n")
}

#[test]
fn child_elements_become_keys_in_document_order() {
    assert_eq!(
        to_json("<root><name>John</name><age>30</age></root>"),
        pretty(&[
            "{",
            "  \"root\": {",
            "    \"name\": \"John\",",
            "    \"age\": 30",
            "  }",
            "}"
        ])
    );
}

#[test]
fn attributes_are_keyed_with_an_at_and_an_underscore() {
    assert_eq!(
        to_json("<a x=\"1\" y=\"t\"/>"),
        "{\n  \"a\": {\n    \"@_x\": 1,\n    \"@_y\": \"t\"\n  }\n}"
    );
}

#[test]
fn text_beside_attributes_or_children_is_the_hash_text_key() {
    assert_eq!(
        to_json("<a x=\"1\">t<b/>u</a>"),
        "{\n  \"a\": {\n    \"@_x\": 1,\n    \"b\": \"\",\n    \"#text\": \"tu\"\n  }\n}"
    );
    assert_eq!(
        to_json("<a>one<b>1</b>two</a>"),
        "{\n  \"a\": {\n    \"b\": 1,\n    \"#text\": \"onetwo\"\n  }\n}"
    );
}

#[test]
fn repeated_children_become_an_array_and_a_lone_child_does_not() {
    assert_eq!(
        to_json("<a><b>1</b></a>"),
        "{\n  \"a\": {\n    \"b\": 1\n  }\n}"
    );
    assert_eq!(
        to_json("<a><b/><b/></a>"),
        "{\n  \"a\": {\n    \"b\": [\n      \"\",\n      \"\"\n    ]\n  }\n}"
    );
}

#[test]
fn a_repeated_child_moves_after_the_keys_that_came_between() {
    // `main` takes the key out and puts it back, so the array lands where its
    // last sibling was, after the `c` that stood between them.
    assert_eq!(
        to_json("<a><b>1</b><c>x</c><b>2</b><b>3</b></a>"),
        "{\n  \"a\": {\n    \"c\": \"x\",\n    \"b\": [\n      1,\n      2,\n      3\n    ]\n  }\n}"
    );
}

#[test]
fn an_attribute_repeated_keeps_the_last_value() {
    assert_eq!(
        to_json("<a b=\"1\" b=\"2\"/>"),
        "{\n  \"a\": {\n    \"@_b\": 2\n  }\n}"
    );
}

#[test]
fn only_the_first_root_is_read() {
    assert_eq!(to_json("<a/><b/>"), "{\n  \"a\": \"\"\n}");
}

#[test]
fn values_that_look_like_numbers_or_booleans_become_them() {
    assert_eq!(to_json("<a>007</a>"), "{\n  \"a\": 7\n}");
    assert_eq!(to_json("<a>true</a>"), "{\n  \"a\": true\n}");
    assert_eq!(
        to_json("<a>9007199254740993</a>"),
        "{\n  \"a\": 9007199254740993\n}"
    );
    assert_eq!(to_json("<a>1e999</a>"), "{\n  \"a\": \"1e999\"\n}");
    assert_eq!(to_json("<a> padded </a>"), "{\n  \"a\": \"padded \"\n}");
}

#[test]
fn the_five_named_entities_are_decoded_and_nothing_else() {
    assert_eq!(
        to_json("<a>&lt;b&gt; &amp; &quot;x&quot; &apos;y&apos;</a>"),
        "{\n  \"a\": \"<b> & \\\"x\\\" 'y'\"\n}"
    );
    // `main` decodes one entity after another, so `&amp;lt;` goes on to `<`.
    assert_eq!(to_json("<a>&amp;lt;</a>"), "{\n  \"a\": \"<\"\n}");
    // A numeric or an undeclared entity is left as written.
    assert_eq!(to_json("<a>&#65;</a>"), "{\n  \"a\": \"&#65;\"\n}");
    assert_eq!(to_json("<a>&x;</a>"), "{\n  \"a\": \"&x;\"\n}");
}

#[test]
fn cdata_is_taken_as_it_is() {
    assert_eq!(
        to_json("<a><![CDATA[<b>&amp;</b>]]></a>"),
        "{\n  \"a\": \"<b>&amp;</b>\"\n}"
    );
    assert_eq!(
        to_json("<a>pre<![CDATA[mid]]>post</a>"),
        "{\n  \"a\": \"premidpost\"\n}"
    );
}

#[test]
fn comments_and_the_declaration_are_skipped() {
    assert_eq!(
        to_json("<a><!-- c -->x<!-- d --></a>"),
        "{\n  \"a\": \"x\"\n}"
    );
    assert_eq!(
        to_json("<?xml version=\"1.0\"?><!-- c --><a/>"),
        "{\n  \"a\": \"\"\n}"
    );
}

#[test]
fn a_processing_instruction_inside_an_element_is_refused() {
    assert_eq!(
        xml_to_json_text("<a><?pi data?>x</a>").unwrap_err(),
        "Invalid XML: Expected element/attribute name"
    );
}

#[test]
fn a_namespace_prefix_is_part_of_the_name() {
    assert_eq!(
        to_json("<ns:root xmlns:ns=\"u\"><ns:item>1</ns:item></ns:root>"),
        "{\n  \"ns:root\": {\n    \"@_xmlns:ns\": \"u\",\n    \"ns:item\": 1\n  }\n}"
    );
}

#[test]
fn unicode_text_is_kept() {
    assert_eq!(to_json("<a>日本語🎉</a>"), "{\n  \"a\": \"日本語🎉\"\n}");
}

#[test]
fn a_document_type_is_refused_so_no_entity_is_ever_defined_or_expanded() {
    for source in [
        "<!DOCTYPE a><a/>",
        "<!DOCTYPE a [<!ENTITY x \"y\">]><a>&x;</a>",
        "<!DOCTYPE a [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><a>&x;</a>",
    ] {
        assert_eq!(
            xml_to_json_text(source).unwrap_err(),
            "Invalid XML: Expected element/attribute name",
            "{source}"
        );
    }
}

#[test]
fn what_is_not_xml_is_narrated_as_main_narrates_it() {
    for (source, message) in [
        ("<a>", "Invalid XML: Unclosed tag <a>"),
        (
            "<a></b>",
            "Invalid XML: Mismatched closing tag: expected </a>, found </b>",
        ),
        (
            "<a b=1/>",
            "Invalid XML: Expected quote for attribute value",
        ),
    ] {
        assert_eq!(xml_to_json_text(source).unwrap_err(), message, "{source}");
    }
}
