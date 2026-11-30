//! The wasm-pack package React imports as `markdown`: one export per
//! `logic-markdown` function (ADR-0035 §5).

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn markdown_to_html(md: &str) -> String {
    logic_markdown::markdown_to_html(md)
}

#[wasm_bindgen]
pub fn html_to_markdown(html: &str) -> String {
    logic_markdown::html_to_markdown(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_to_html_renders_html() {
        assert_eq!(markdown_to_html("# **a**"), "<h1><strong>a</strong></h1>\n");
    }

    #[test]
    fn html_to_markdown_writes_markdown() {
        assert_eq!(html_to_markdown("<h2><em>a</em></h2>"), "## _a_\n");
    }
}
