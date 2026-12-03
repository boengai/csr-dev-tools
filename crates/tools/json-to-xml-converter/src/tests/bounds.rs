//! What a hostile document costs: the entity bombs are never expanded, and
//! nesting is refused past the depth limit, in both directions. These are not
//! compared with `main` (the corpus holds the shapes that are): they hold what
//! the sizes would cost, which a corpus of a few thousand items cannot. A
//! reader that expanded, recursed without a bound or went quadratic would not
//! come back from them.

use super::{json_to_xml_text, xml_to_json_text};

const TOO_DEEP: &str = "Invalid XML: Nesting is too deep (more than 128 levels)";

/// `count` items, each made by `item`, one after the other.
fn each(count: usize, item: impl Fn(usize) -> String) -> String {
    (0..count).map(item).collect::<Vec<_>>().concat()
}

#[test]
fn a_billion_laughs_document_is_refused_unread() {
    // Each entity is ten of the one below it: a billion `lol`s at the ninth.
    let entities = each(9, |n| match n {
        0 => "<!ENTITY lol1 \"lol\">".to_owned(),
        _ => format!(
            "<!ENTITY lol{} \"{}\">",
            n + 1,
            format!("&lol{n};").repeat(10)
        ),
    });
    let source = format!("<?xml version=\"1.0\"?><!DOCTYPE lolz [{entities}]><lolz>&lol9;</lolz>");
    assert_eq!(
        xml_to_json_text(&source).unwrap_err(),
        "Invalid XML: Expected element/attribute name"
    );
}

#[test]
fn an_entity_reference_is_never_expanded() {
    // Undeclared, so it stays as it was written, however many are asked for.
    let source = format!("<r>{}</r>", "&lol;".repeat(100_000));
    assert_eq!(
        xml_to_json_text(&source).unwrap(),
        format!("{{\n  \"r\": \"{}\"\n}}", "&lol;".repeat(100_000))
    );
}

#[test]
fn xml_nesting_is_refused_at_129_levels_and_read_at_128() {
    let deep = |levels: usize| format!("{}x{}", "<a>".repeat(levels), "</a>".repeat(levels));
    assert!(xml_to_json_text(&deep(128)).is_ok());
    assert_eq!(xml_to_json_text(&deep(129)).unwrap_err(), TOO_DEEP);
}

#[test]
fn xml_nested_far_past_the_limit_is_refused_without_following_it() {
    for levels in [10_000, 1_000_000] {
        let source = "<a>".repeat(levels);
        assert_eq!(xml_to_json_text(&source).unwrap_err(), TOO_DEEP);
    }
}

#[test]
fn json_nesting_is_refused_past_the_limit_by_the_json_reader() {
    for levels in [129, 10_000, 1_000_000] {
        let source = format!("{{\"a\":{}", "[".repeat(levels));
        let error = json_to_xml_text(&source).unwrap_err();
        assert!(
            error.starts_with("Invalid JSON: recursion limit exceeded"),
            "{error}"
        );
    }
}

#[test]
fn a_long_run_of_siblings_of_one_name_is_read_in_linear_time() {
    let source = format!("<r>{}</r>", "<k>1</k>".repeat(200_000));
    let json = xml_to_json_text(&source).unwrap();
    assert_eq!(json.matches("      1").count(), 200_000);
}

#[test]
fn a_very_wide_document_is_converted_in_linear_time() {
    let wide = format!(
        "<r>{}</r>",
        each(50_000, |n| format!("<k{n} a=\"1\">{n}</k{n}>"))
    );
    let json = xml_to_json_text(&wide).unwrap();
    let back = json_to_xml_text(&json).unwrap();
    assert!(back.starts_with("<r>\n  <k0 a=\"1\">0</k0>\n  <k1 a=\"1\">1</k1>\n"));
}

#[test]
fn many_attributes_and_long_text_are_read_in_linear_time() {
    let source = format!(
        "<r {}>{}</r>",
        each(50_000, |n| format!("a{n}=\"{n}\" ")),
        "&amp;".repeat(500_000)
    );
    let json = xml_to_json_text(&source).unwrap();
    assert!(json.len() > 500_000);
}

#[test]
fn a_long_key_over_a_long_array_is_refused_before_it_is_written() {
    // 1 MiB of input that would be about 140 MiB of XML, the key written twice
    // for each item (`logic(parsers)` bounds the output).
    let key = "k".repeat(1 << 20);
    let source = format!("{{\"{key}\":[{}]}}", ["1"; 70].join(","));
    assert_eq!(
        json_to_xml_text(&source).unwrap_err(),
        "Output is too large (more than 64 MiB)"
    );
}
