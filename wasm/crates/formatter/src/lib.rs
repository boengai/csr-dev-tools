//! The wasm-pack package React imports as `formatter`: one export per
//! `logic-formatter` function (ADR-0035 §5).

use logic_formatter::{css, html, js, sql};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn format_css(input: &str, indent: u32, use_tabs: bool) -> String {
    css::format(input, indent, use_tabs)
}

#[wasm_bindgen]
pub fn minify_css(input: &str) -> String {
    css::minify(input)
}

#[wasm_bindgen]
pub fn format_html(input: &str, indent: u32, use_tabs: bool) -> String {
    html::format(input, indent, use_tabs)
}

#[wasm_bindgen]
pub fn minify_html(input: &str) -> String {
    html::minify(input)
}

#[wasm_bindgen]
pub fn format_js(input: &str, indent: u32, use_tabs: bool) -> String {
    js::format(input, indent, use_tabs)
}

#[wasm_bindgen]
pub fn minify_js(input: &str) -> String {
    js::minify(input)
}

#[wasm_bindgen]
pub fn format_sql(input: &str, dialect: &str, indent: u32) -> String {
    sql::format(input, dialect, indent)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The width and the tab flag change the output differently, so passing
    // either one wrong shows.
    #[test]
    fn format_css_passes_the_indent_on() {
        assert_eq!(format_css("a{b:c}", 3, false), "a {\n   b: c\n}\n");
        assert_eq!(format_css("a{b:c}", 3, true), "a {\n\tb: c\n}\n");
    }

    #[test]
    fn minify_css_minifies_css() {
        assert_eq!(minify_css("a { b : c; }"), "a{b:c}");
    }

    #[test]
    fn format_html_passes_the_indent_on() {
        assert_eq!(format_html("<a>b</a>", 3, false), "<a>\n   b\n</a>");
        assert_eq!(format_html("<a>b</a>", 3, true), "<a>\n\tb\n</a>");
    }

    // The JavaScript minifier would strip the `//` and keep the comment.
    #[test]
    fn minify_html_minifies_html() {
        assert_eq!(minify_html("<a> <!-- b --> //c </a>"), "<a> //c </a>");
    }

    #[test]
    fn format_js_passes_the_indent_on() {
        assert_eq!(format_js("a{b}", 3, false), "a {\n   b\n}");
        assert_eq!(format_js("a{b}", 3, true), "a {\n\tb\n}");
    }

    #[test]
    fn minify_js_minifies_javascript() {
        assert_eq!(minify_js("a { b } // c"), "a { b }");
    }

    #[test]
    fn format_sql_passes_the_indent_on() {
        assert_eq!(format_sql("select a", "mysql", 3), "SELECT\n   a");
    }
}
