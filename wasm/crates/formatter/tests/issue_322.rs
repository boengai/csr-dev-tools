//! The examples of #322 items 3 to 8 (and 1 and 2, which the same fix covers),
//! pinned through the exported functions.

use formatter::*;

#[test]
fn a_line_comment_keeps_its_line_break() {
    assert_eq!(format_js("x=1// c\ny=2", 2, false), "x=1// c\ny=2");
    assert_eq!(
        format_sql("a = 1 -- note\nwhere_x = 2", "standard", 2),
        "a = 1 -- note\n  where_x = 2"
    );
}

#[test]
fn minify_js_keeps_strings_and_template_literals() {
    assert_eq!(minify_js("x = \"a    b\""), "x = \"a    b\"");
    assert_eq!(minify_js("u = `http://host`; v()"), "u = `http://host`; v()");
}

#[test]
fn format_css_keeps_pseudo_selectors() {
    assert_eq!(format_css("a:hover{b:c}", 2, false), "a:hover {\n  b: c\n}\n");
    assert_eq!(
        format_css("a::before{b:c}", 2, false),
        "a::before {\n  b: c\n}\n"
    );
}

#[test]
fn minify_css_keeps_strings() {
    assert_eq!(minify_css("a{content:\";}\"}"), "a{content:\";}\"}");
}

#[test]
fn minify_html_keeps_a_nested_kept_block_and_never_leaks_a_placeholder() {
    assert_eq!(
        minify_html("<code><pre> a </pre></code>"),
        "<code><pre> a </pre></code>"
    );
    for input in ["<script></pre><pre></script>", "İ<pre>  a  </pre>"] {
        let out = minify_html(input);
        assert_eq!(out, input);
        assert!(!out.contains("PRESERVE"));
    }
}

#[test]
fn format_sql_keeps_an_unterminated_block_comment_whole() {
    assert_eq!(format_sql("select /*abc", "standard", 2), "SELECT\n  /*abc");
}
