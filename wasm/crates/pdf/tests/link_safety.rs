//! Link and markup safety of the compiled preview SVG (#254).
//!
//! The preview SVG is written into the page with `innerHTML`, under a CSP with
//! no `'unsafe-inline'` for scripts or styles. These tests compile through the
//! public `compile_markdown` entry point — and, for HTML to PDF, through
//! `markdown::html_to_markdown` first, as `compileHtmlToPdf` does — and check
//! every page of the SVG.

use pdf::compile_markdown;

fn svg_pages(md: &str) -> Vec<String> {
    let result = compile_markdown(md).expect("compile should succeed");
    assert!(result.page_count() >= 1, "expected at least 1 page");
    (0..result.page_count())
        .map(|i| result.page_svg(i).expect("page should exist"))
        .collect()
}

fn hrefs(svgs: &[String]) -> Vec<String> {
    let mut out = vec![];
    for svg in svgs {
        let mut rest = svg.as_str();
        while let Some(start) = rest.find("href=\"") {
            rest = &rest[start + 6..];
            let end = rest.find('"').unwrap_or(rest.len());
            out.push(rest[..end].to_string());
            rest = &rest[end..];
        }
    }
    out
}

/// Link targets the preview may carry: the allowed schemes, plus Typst's own
/// in-document `#` references (glyph `<use href="#g..">`).
fn assert_only_safe_hrefs(svgs: &[String]) {
    for href in hrefs(svgs) {
        let lower = href.trim().to_ascii_lowercase();
        let safe = lower.starts_with('#')
            || lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("mailto:");
        assert!(safe, "unsafe href in preview SVG: {href:?}");
    }
}

const UNSAFE_LINKS_MD: &str = "\
[js](javascript:alert(1)) \
[data](data:text/html,<script>alert(1)</script>) \
[mixed](JaVaScRiPt:alert(1)) \
[ok](https://example.com/ok)
";

#[test]
fn markdown_path_drops_unsafe_link_targets() {
    let svgs = svg_pages(UNSAFE_LINKS_MD);
    assert_only_safe_hrefs(&svgs);
    assert!(
        hrefs(&svgs).iter().any(|h| h == "https://example.com/ok"),
        "the https link should survive"
    );
}

#[test]
fn html_path_drops_unsafe_link_targets() {
    let html = r#"<p>
<a href="javascript:alert(1)">js</a>
<a href="data:text/html,x">data</a>
<a href="  JavaScript:alert(1)">mixed</a>
<a href="https://example.com/ok">ok</a>
</p>"#;
    let md = markdown::html_to_markdown(html);
    let svgs = svg_pages(&md);
    assert_only_safe_hrefs(&svgs);
    assert!(
        hrefs(&svgs).iter().any(|h| h == "https://example.com/ok"),
        "the https link should survive, md was: {md}"
    );
}

/// Every construct `md_to_typst` emits. A Typst bump that starts writing
/// inline styles, scripts or foreign HTML into the SVG fails here.
const KITCHEN_SINK_MD: &str = r#"# Heading 1

## Heading 2

A paragraph with **bold**, *italic*, ~~struck~~, `inline code` and a
hard break
then [a link](https://example.com/?on=1&onload=x) and <a@b.c>.

- bullet
- [ ] task
  1. nested ordered
  2. second

> A block quote.

---

```rust
fn main() { println!("hi"); }
```

    indented code

| a | b |
|---|---|
| 1 | 2 |

![dropped image](https://example.com/x.png)
"#;

#[test]
fn kitchen_sink_svg_has_no_style_script_or_event_handlers() {
    let svgs = svg_pages(KITCHEN_SINK_MD);
    for (i, svg) in svgs.iter().enumerate() {
        let lower = svg.to_ascii_lowercase();
        for needle in ["<style", "style=", "<script", "<foreignobject"] {
            assert!(!lower.contains(needle), "page {i} contains {needle:?}");
        }
        // Attribute-shaped `on*=`: preceded by whitespace, so a URL query
        // like `?on=1&onload=x` inside an href value cannot trip it.
        let bytes = lower.as_bytes();
        for (at, _) in lower.match_indices("on") {
            let preceded_by_space = at > 0 && bytes[at - 1].is_ascii_whitespace();
            if !preceded_by_space {
                continue;
            }
            let name_end = lower[at..]
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                .map_or(lower.len(), |n| at + n);
            assert!(
                !lower[name_end..].starts_with('='),
                "page {i} has an event-handler attribute: {:?}",
                &lower[at..name_end]
            );
        }
    }
    assert_only_safe_hrefs(&svgs);
}
