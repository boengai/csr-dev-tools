//! Link and markup safety of the compiled preview SVG (#254).
//!
//! The preview SVG is written into the page with `innerHTML`, under a CSP with
//! no `'unsafe-inline'` for scripts or styles. These tests compile through the
//! public `compile_markdown` entry point — and, for HTML to PDF, through
//! `markdown::html_to_markdown` first, as `compileHtmlToPdf` does — and check
//! every page of the SVG.

use pdf::{CompileResult, compile_markdown};

// `compile_markdown` returns here only on success: off wasm32, the `JsError`
// of a refusal panics.
fn svg_pages(result: &CompileResult) -> Vec<String> {
    assert!(result.page_count() >= 1, "expected at least 1 page");
    let pages: Vec<String> = (0..result.page_count())
        .filter_map(|i| result.page_svg(i))
        .collect();
    assert_eq!(pages.len(), result.page_count(), "every page should exist");
    pages
}

/// The PDF's link annotations are written as readable `/URI (..)` strings,
/// so a byte search finds every target (the guard below proves it does).
fn assert_pdf_links_safe(result: &CompileResult) {
    let bytes = result.pdf();
    let text = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
    assert!(
        text.contains("example.com/ok"),
        "the https link should be readable in the PDF bytes"
    );
    for scheme in ["javascript:", "data:"] {
        assert!(!text.contains(scheme), "PDF contains a {scheme} target");
    }
}

fn hrefs(svgs: &[String]) -> Vec<String> {
    svgs.iter()
        .flat_map(|svg| svg.split("href=\"").skip(1))
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_owned)
        .collect()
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
    let result = compile_markdown(UNSAFE_LINKS_MD).unwrap();
    let svgs = svg_pages(&result);
    assert_only_safe_hrefs(&svgs);
    assert!(
        hrefs(&svgs).iter().any(|h| h == "https://example.com/ok"),
        "the https link should survive"
    );
    assert_pdf_links_safe(&result);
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
    let result = compile_markdown(&md).unwrap();
    let svgs = svg_pages(&result);
    assert_only_safe_hrefs(&svgs);
    assert!(
        hrefs(&svgs).iter().any(|h| h == "https://example.com/ok"),
        "the https link should survive, md was: {md}"
    );
    assert_pdf_links_safe(&result);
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
    let svgs = svg_pages(&compile_markdown(KITCHEN_SINK_MD).unwrap());
    for (i, svg) in svgs.iter().enumerate() {
        let lower = svg.to_ascii_lowercase();
        for needle in ["<style", "style=", "<script", "<foreignobject"] {
            assert!(!lower.contains(needle), "page {i} contains {needle:?}");
        }
        assert_no_event_handler_attrs(i, &lower);
    }
    assert_only_safe_hrefs(&svgs);
    // Guards the href scan itself: if typst-svg stopped writing `href="…"`,
    // the safe-href check above would pass vacuously.
    let found = hrefs(&svgs);
    assert!(
        found
            .iter()
            .any(|h| h.starts_with("https://example.com/?on=1")),
        "kitchen-sink https link not found in hrefs: {found:?}"
    );
}

/// No attribute-shaped `on*=`: a match must follow whitespace, so a URL query
/// like `?on=1&onload=x` inside an href value cannot trip it.
fn assert_no_event_handler_attrs(page: usize, lower_svg: &str) {
    for word in lower_svg.split(|c: char| c.is_ascii_whitespace()).skip(1) {
        if !word.starts_with("on") {
            continue;
        }
        let after_name =
            word.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        assert!(
            !after_name.starts_with('='),
            "page {page} has an event-handler attribute: {word:?}"
        );
    }
}

/// `typst-svg` writes a link target into `href="…"` escaping only the quote,
/// so a `&` or `<` in it came out raw and the preview SVG was not well-formed
/// XML (#350). The PDF keeps the target as written.
#[test]
fn link_targets_are_escaped_in_the_preview_svg() {
    let md = "[a](http://x.com/?a=1&b=<2>) [b](http://y.com/?q=\"x\"&amp;z=1) [c](https://example.com/ok)";
    let svgs = svg_pages(&compile_markdown(md).unwrap());
    let found = hrefs(&svgs);
    assert!(!found.is_empty(), "the links should be in the SVG");
    for href in &found {
        assert!(
            !href.contains('<') && !href.contains('>'),
            "raw angle bracket in href {href:?}"
        );
        // Every `&` starts an entity, not a bare ampersand.
        for (i, _) in href.match_indices('&') {
            let rest = href.get(i..).unwrap_or_default();
            assert!(
                ["&amp;", "&quot;", "&lt;", "&gt;"]
                    .iter()
                    .any(|e| rest.starts_with(e)),
                "bare `&` in href {href:?}"
            );
        }
    }
    // The Markdown decodes the entity in the second target, so it is a plain `&`.
    assert!(
        found.contains(&"http://x.com/?a=1&amp;b=%3C2%3E".to_string()),
        "got {found:?}"
    );
    assert!(
        found.contains(&"http://y.com/?q=%22x%22&amp;z=1".to_string()),
        "got {found:?}"
    );
    assert!(found.contains(&"https://example.com/ok".to_string()));
    assert_only_safe_hrefs(&svgs);
}
