//! `css::format` and `css::minify`, compared on their whole output. The
//! quirks pinned here are what React shows today; a split keeps them.

use logic_formatter::css::{format, minify};

fn beautify(input: &str) -> String {
    format(input, 2, false)
}

#[test]
fn format_puts_each_declaration_on_its_own_line() {
    assert_eq!(
        beautify("body{color:red;margin:0}"),
        "body {\n  color: red;\n  margin: 0\n}\n"
    );
}

#[test]
fn format_indents_with_the_width_it_is_given_or_one_tab() {
    assert_eq!(
        format("body{color:red}", 4, false),
        "body {\n    color: red\n}\n"
    );
    assert_eq!(format("a{b{c:d}}", 0, false), "a {\nb {\nc: d\n}\n}\n");
    assert_eq!(
        format("a{b{c:d}}", 4, true),
        "a {\n\tb {\n\t\tc: d\n\t}\n}\n"
    );
}

#[test]
fn format_nests_rules_and_returns_to_the_outer_depth() {
    assert_eq!(
        beautify("@media screen{a{color:red}p{x:y;}}q{}"),
        "@media screen {\n  a {\n    color: red\n  }\n  p {\n    x: y;\n  }\n}\nq {\n}\n"
    );
}

#[test]
fn format_collapses_whitespace_and_drops_it_around_structure() {
    assert_eq!(
        beautify("  ul \n\t li   {\n  color :red ;\n}  "),
        "ul li {\n  color: red;\n}\n"
    );
    assert_eq!(beautify("a{color: red}"), "a {\n  color: red\n}\n");
    assert_eq!(beautify("a{ x:y; z:w }"), "a {\n  x: y;\n  z: w\n}\n");
    // Any Unicode whitespace counts.
    assert_eq!(beautify("a\u{a0}\u{2028}b{}"), "a b {\n}\n");
}

#[test]
fn format_closes_more_braces_than_were_opened() {
    assert_eq!(beautify("}a{}}b"), "\n}\na {\n}\n}\nb\n");
}

#[test]
fn format_copies_strings_unread() {
    assert_eq!(
        beautify("a{content:\"x { ; : }  /* y */ \\\" z\";q:'\\'}'}"),
        "a {\n  content: \"x { ; : }  /* y */ \\\" z\";\n  q: '\\'}'\n}\n"
    );
    assert_eq!(beautify("a \"b  {"), "a \"b  {\n");
    assert_eq!(beautify("'a\\"), "'a\\\n");
    assert_eq!(beautify("\"a\" b"), "\"a\" b\n");
}

#[test]
fn format_drops_comments() {
    assert_eq!(beautify("a{/* c { */color:red}"), "a {\n  color: red\n}\n");
    assert_eq!(beautify("a{x:y}/* never closed }"), "a {\n  x: y\n}\n");
    assert_eq!(beautify("/**/a/*b*/c"), "ac\n");
    // A `/*` inside a comment takes its `*`, so `/*/` does not close it.
    assert_eq!(beautify("/* a /*/ b */x"), "x\n");
    assert_eq!(beautify("/* a /*/ x"), "");
    // A lone `/` or `*` is an ordinary character.
    assert_eq!(beautify("w:calc(1px / 2 * 3)/"), "w: calc(1px / 2 * 3)/\n");
}

#[test]
fn format_returns_nothing_for_blank_or_comment_only_input() {
    assert_eq!(beautify(""), "");
    assert_eq!(beautify(" \n\t "), "");
    assert_eq!(beautify("/* only */"), "");
}

#[test]
fn minify_removes_whitespace_and_the_last_semicolon_of_a_rule() {
    assert_eq!(
        minify("body {\n  color: red;\n  margin: 0;\n}"),
        "body{color:red;margin:0}"
    );
    assert_eq!(minify("  a  b \n > c  "), "a b > c");
}

#[test]
fn minify_drops_the_space_on_either_side_of_structure() {
    assert_eq!(minify("x { y } z : w ; v , u"), "x{y}z:w;v,u");
    assert_eq!(minify("a\u{a0}b"), "a b");
}

#[test]
fn minify_keeps_a_semicolon_that_no_brace_follows() {
    assert_eq!(minify("a:b;"), "a:b;");
    assert_eq!(minify("a{b:c;;}"), "a{b:c;}");
    assert_eq!(minify("a{b:c;/* d */}"), "a{b:c}");
    assert_eq!(minify(";x}"), ";x}");
}

#[test]
fn minify_copies_strings_unread() {
    assert_eq!(
        minify(".foo { content: \"hello { world }  /* */\"; }"),
        ".foo{content:\"hello { world }  /* */\"}"
    );
    assert_eq!(
        minify(".bar { background: url(\"data:image/svg+xml;base64,abc\"); }"),
        ".bar{background:url(\"data:image/svg+xml;base64,abc\")}"
    );
    assert_eq!(minify("a{b:'\\'  ,'}"), "a{b:'\\'  ,'}");
    assert_eq!(minify("\"a  \\"), "\"a  \\");
    assert_eq!(minify("a{b:\";  }\"}"), "a{b:\";  }\"}");
    assert_eq!(minify("a{content:\";}\"}"), "a{content:\";}\"}");
    assert_eq!(minify("a{content:\";}\";}"), "a{content:\";}\"}");
    assert_eq!(minify("a { content: '; }' ; }"), "a{content:'; }'}");
}

#[test]
fn minify_strips_comments() {
    assert_eq!(
        minify("/* comment */body { color: red; }"),
        "body{color:red}"
    );
    assert_eq!(minify("a/**/b/*/*/c"), "abc");
    assert_eq!(minify("a / b * c /"), "a / b * c /");
    // The space before a comment stays, and so does the one after it.
    assert_eq!(minify("a /* x */ b"), "a  b");
}

#[test]
fn minify_drops_a_comment_that_never_closes_whole() {
    assert_eq!(minify("a/*xyz"), "a");
    assert_eq!(minify("a/*"), "a");
    assert_eq!(minify("a/**"), "a");
    assert_eq!(minify("a/*/"), "a");
    assert_eq!(minify("a/*x\""), "a");
    assert_eq!(minify("a{b:c}/*abc"), "a{b:c}");
}

#[test]
fn minify_still_drops_the_last_semicolon() {
    assert_eq!(minify("a{b:c;d:e;}"), "a{b:c;d:e}");
    assert_eq!(minify("a{b:c; /* x */ }"), "a{b:c}");
    // An escaped semicolon is text.
    assert_eq!(minify("a{b:c\\;}"), "a{b:c\\;}");
}

#[test]
fn minify_returns_nothing_for_blank_input() {
    assert_eq!(minify(""), "");
    assert_eq!(minify(" \n "), "");
}

// The colon of a pseudo-class or pseudo-element is no property's: it takes no
// space (#322).
#[test]
fn format_keeps_pseudo_class_selectors_whole() {
    assert_eq!(beautify("a:hover{b:c}"), "a:hover {\n  b: c\n}\n");
    assert_eq!(beautify("a::before{b:c}"), "a::before {\n  b: c\n}\n");
    assert_eq!(
        beautify("a:not(:hover) , li:nth-child(2n+1){b:c}"),
        "a:not(:hover) , li:nth-child(2n+1) {\n  b: c\n}\n"
    );
    assert_eq!(beautify("a :hover{b:c}"), "a :hover {\n  b: c\n}\n");
    assert_eq!(
        beautify("a{&:hover{x:y}z:w}"),
        "a {\n  &:hover {\n    x: y\n  }\n  z: w\n}\n"
    );
}

#[test]
fn format_still_spaces_the_colon_of_a_declaration() {
    assert_eq!(beautify("a{b:c;d : e}"), "a {\n  b: c;\n  d: e\n}\n");
    assert_eq!(beautify("color:red;margin:0"), "color: red;\nmargin: 0\n");
    assert_eq!(beautify("a{b: c}"), "a {\n  b: c\n}\n");
    // Only the first colon of a declaration is spaced.
    assert_eq!(
        beautify("a{filter:progid:DX.Foo(x=1)}"),
        "a {\n  filter: progid:DX.Foo(x=1)\n}\n"
    );
}

#[test]
fn format_spaces_an_at_rules_feature_colon_but_not_a_selectors() {
    assert_eq!(
        beautify("@media (min-width:100px){a:hover{b:c}}"),
        "@media (min-width: 100px) {\n  a:hover {\n    b: c\n  }\n}\n"
    );
    assert_eq!(
        beautify("@supports selector(a:hover){b{c:d}}"),
        "@supports selector(a:hover) {\n  b {\n    c: d\n  }\n}\n"
    );
    assert_eq!(
        beautify("@supports (a:b) and selector(c:focus-within){d{e:f}}"),
        "@supports (a: b) and selector(c:focus-within) {\n  d {\n    e: f\n  }\n}\n"
    );
}

#[test]
fn format_keeps_an_unquoted_url_whole() {
    assert_eq!(
        beautify("a{background:url(http://x/y.png);b:c}"),
        "a {\n  background: url(http://x/y.png);\n  b: c\n}\n"
    );
    assert_eq!(
        beautify("a{background:URL( data:image/png;base64,AA== )}"),
        "a {\n  background: URL( data:image/png;base64,AA== )\n}\n"
    );
    // A comment opener in it does not hide the selectors after it.
    assert_eq!(
        beautify("a{background:url(x/*y)}b:hover{c:d}"),
        "a {\n  background: url(x/*y)\n}\nb:hover {\n  c: d\n}\n"
    );
}
