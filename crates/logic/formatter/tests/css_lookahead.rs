//! What `css::format` reads ahead for: a colon looks to the end of its
//! statement to tell a selector from a declaration, and an unquoted `url(` is
//! one token. Every case pins an answer the first test of its kind could not.

use logic_formatter::css::{format, minify};

fn beautify(input: &str) -> String {
    format(input, 2, false)
}

#[test]
fn a_space_is_never_doubled_around_a_comment() {
    assert_eq!(beautify("a /* c */ b{}"), "a b {\n}\n");
    assert_eq!(minify("a /* c */ b{}"), "a  b{}");
}

#[test]
fn a_selector_test_ends_at_its_own_parenthesis() {
    assert_eq!(
        beautify("@supports selector(a:hover) and (b:c){d{e:f}}"),
        "@supports selector(a:hover) and (b: c) {\n  d {\n    e: f\n  }\n}\n"
    );
    // A parenthesis inside the test does not end it.
    assert_eq!(
        beautify("@supports selector(a:not(b):hover){c{d:e}}"),
        "@supports selector(a:not(b):hover) {\n  c {\n    d: e\n  }\n}\n"
    );
    assert_eq!(
        beautify("@supports selector(a:is(:not(b):hover):focus){c{d:e}}"),
        "@supports selector(a:is(:not(b):hover):focus) {\n  c {\n    d: e\n  }\n}\n"
    );
}

#[test]
fn only_the_name_selector_opens_a_selector_test() {
    // Eight characters before the `(` that are not `selector`, after a space.
    assert_eq!(
        beautify("@media xxxxxxx (a:b){c{d:e}}"),
        "@media xxxxxxx (a: b) {\n  c {\n    d: e\n  }\n}\n"
    );
}

#[test]
fn a_statement_that_starts_with_a_string_is_still_in_its_at_rule() {
    assert_eq!(
        beautify(r#"@media x{"a":b;c:d}"#),
        "@media x {\n  \"a\":b;\n  c: d\n}\n"
    );
}

#[test]
fn a_colon_reads_the_statement_it_was_first_asked_about() {
    // The `;` inside the parenthesis ends the statement for the formatter, but
    // the lookahead read through it: the second colon uses that answer.
    assert_eq!(beautify("a:(x;c:d{e}"), "a: (x;\nc: d {\n  e\n}\n");
    // A colon after the end it read to asks again.
    assert_eq!(beautify("a:b{:c}"), "a:b {\n  : c\n}\n");
    assert_eq!(beautify("a:b{}c:d{}"), "a:b {\n}\nc:d {\n}\n");
}

#[test]
fn a_colon_reads_from_the_character_after_it() {
    assert_eq!(beautify("x(:b{c:d}"), "x(:b {\n  c: d\n}\n");
    assert_eq!(beautify(":hover{a:b}"), ":hover {\n  a: b\n}\n");
    assert_eq!(beautify("a:{b}"), "a: {\n  b\n}\n");
    assert_eq!(beautify("a:u{b:c}"), "a:u {\n  b: c\n}\n");
    assert_eq!(beautify("a:bu{b:c}"), "a:bu {\n  b: c\n}\n");
}

#[test]
fn a_parenthesis_hides_the_end_of_a_statement_from_a_colon() {
    assert_eq!(beautify("a:b(c;d){e:f}"), "a:b(c;\nd) {\n  e: f\n}\n");
    assert_eq!(beautify("a:b(c){d:e}"), "a:b(c) {\n  d: e\n}\n");
}

#[test]
fn a_colon_reads_past_an_escape_a_string_and_a_comment() {
    assert_eq!(beautify(r"a:\;b{c:d}"), "a:\\;\nb {\n  c: d\n}\n");
    assert_eq!(beautify(r#"a:"x;"{b:c}"#), "a:\"x;\" {\n  b: c\n}\n");
    assert_eq!(beautify("a:b/*;*/{c:d}"), "a:b {\n  c: d\n}\n");
    assert_eq!(beautify("a:b/*;*/;c:d"), "a: b;\nc: d\n");
    // A comment that never closes takes the rest, so no selector follows.
    assert_eq!(beautify("a:b/*;{c:d}"), "a: b\n");
}

#[test]
fn a_colon_reads_past_an_unquoted_url() {
    assert_eq!(beautify("a:url(x;y){b:c}"), "a:url(x;y) {\n  b: c\n}\n");
    assert_eq!(beautify("a:url(x{y){b:c}"), "a:url(x{y) {\n  b: c\n}\n");
    assert_eq!(
        beautify("a:URL( x/*y ){b:c}"),
        "a:URL( x/*y ) {\n  b: c\n}\n"
    );
    // A url that never closes takes the rest.
    assert_eq!(beautify("a:url("), "a: url(\n");
    assert_eq!(beautify("a:url(x"), "a: url(x\n");
}

#[test]
fn an_unquoted_url_is_one_token_to_its_closing_parenthesis() {
    assert_eq!(
        beautify("a{b:url( c;d )e;f:g}"),
        "a {\n  b: url( c;d )e;\n  f: g\n}\n"
    );
    assert_eq!(
        beautify("a{b:URL(c;d)e;f:g}"),
        "a {\n  b: URL(c;d)e;\n  f: g\n}\n"
    );
    assert_eq!(
        beautify("a{b:\turl(c;d)e;f:g}"),
        "a {\n  b: url(c;d)e;\n  f: g\n}\n"
    );
    assert_eq!(
        beautify("a{b:url(;)}e:hover{f:g}"),
        "a {\n  b: url(;)\n}\ne:hover {\n  f: g\n}\n"
    );
    // A backslash takes the parenthesis after it.
    assert_eq!(
        beautify(r"a{b:url(\);x;y)z;w:v}"),
        "a {\n  b: url(\\);x;y)z;\n  w: v\n}\n"
    );
    // One that never closes takes the rest.
    assert_eq!(beautify("a{b:url(c;d"), "a {\n  b: url(c;d\n");
    assert_eq!(beautify("a{b:url(x}c:d{e:f}"), "a {\n  b: url(x}c:d{e:f}\n");
}

#[test]
fn a_quoted_url_is_a_function_around_a_string() {
    assert_eq!(
        beautify(r#"a{b:url("c;d")e;f:g}"#),
        "a {\n  b: url(\"c;d\")e;\n  f: g\n}\n"
    );
    assert_eq!(
        beautify(r#"a{b:url(  "x;y"  );z:w}"#),
        "a {\n  b: url( \"x;y\" );\n  z: w\n}\n"
    );
}

#[test]
fn url_is_a_token_only_at_the_start_of_a_name() {
    let name = |prefix: &str| format!("a{{b:{prefix}url(c;d)e}}");
    // Not the url token: its `;` ends the declaration.
    for prefix in ["x", "Z", "0", "-", "_"] {
        assert_eq!(
            beautify(&name(prefix)),
            format!("a {{\n  b: {prefix}url(c;\n  d)e\n}}\n"),
            "{prefix}"
        );
    }
    assert_eq!(beautify(&name("")), "a {\n  b: url(c;d)e\n}\n");
}
