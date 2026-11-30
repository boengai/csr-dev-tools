//! Markdown to HTML and HTML to Markdown, for the Markdown Tools (ADR-0035 §5).
//!
//! Both are hand-written parsers for the subset the Tools need. The HTML that
//! [`markdown_to_html`] writes is not safe to insert into a page as it is: raw
//! HTML blocks pass through a string-based sanitizer that does not catch
//! everything, so a caller that renders the output must sanitize it again.

mod block;
mod emit;
mod html_parse;
mod html_to_md;
mod inline;
mod sanitize;

/// Renders Markdown as HTML.
pub fn markdown_to_html(md: &str) -> String {
    emit::blocks_to_html(&block::parse_blocks(md))
}

/// Writes HTML as Markdown.
pub fn html_to_markdown(html: &str) -> String {
    html_to_md::convert(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_survives_the_round_trip() {
        let html = markdown_to_html("# Hello");
        assert_eq!(html, "<h1>Hello</h1>\n");
        assert_eq!(html_to_markdown(&html), "# Hello\n");
    }
}
