use logic_pdf::compile_markdown;

#[test]
fn renders_multi_section_document() {
    let md = r#"# Title

A paragraph with **bold** and *italic* text.

## Subheading

- one
- two
- three

```rust
fn main() {
    println!("hello");
}
```

Visit [example](https://example.com).
"#;

    let result = compile_markdown(md).expect("compile should succeed");
    assert!(!result.svgs.is_empty(), "expected at least 1 page");
    assert!(
        result.pdf.len() > 1000,
        "expected substantive PDF bytes, got {}",
        result.pdf.len()
    );

    let svg = result.svgs.first().expect("first page should exist");
    assert!(svg.contains("<svg"), "page should be valid SVG");
    assert!(
        svg.len() > 2000,
        "expected substantive SVG for multi-section doc"
    );
}

#[test]
fn invalid_input_does_not_panic() {
    // Null bytes / control characters survive MD parsing but may break Typst.
    // Result may or may not error depending on Typst tolerance — this test
    // exists to confirm no panic, not to assert a specific error path.
    let result = compile_markdown("\u{0000}");
    let _ = result;
}

#[test]
fn empty_input_returns_empty_result() {
    let result = compile_markdown("").unwrap();
    assert_eq!(result.svgs.len(), 0);
    assert_eq!(result.pdf.len(), 0);
}

#[test]
fn markdown_compiles_to_pdf_and_svg() {
    let result = compile_markdown("# Hello\n\nThis is a paragraph.").unwrap();
    assert!(!result.svgs.is_empty(), "expected at least 1 page");
    assert!(result.pdf.len() > 100, "expected non-trivial PDF bytes");
    let svg = &result.svgs[0];
    assert!(svg.contains("<svg"));
    assert!(svg.len() > 500);
}

// ---- Whole outputs, as develop's wasm build returns them ----

/// What develop's build returns for `golden/document.md`, a document using
/// most of what the translator emits.
const DOCUMENT_MD: &str = include_str!("golden/document.md");
const DOCUMENT_SVG: &str = include_str!("golden/document.svg");

/// Numbers typst-svg's glyph ids in the order they first appear. An id is a
/// hash that Typst does not promise to keep from one build or target to another.
fn number_glyph_ids(svg: &str) -> String {
    let mut seen: Vec<&str> = Vec::new();
    let values: Vec<String> = svg
        .split('"')
        .map(|value| {
            let (hash, id) = match value.strip_prefix('#') {
                Some(reference) => ("#", reference),
                None => ("", value),
            };
            match id.strip_prefix('g').filter(|hex| is_upper_hex(hex)) {
                Some(hex) => {
                    let number = seen.iter().position(|s| *s == hex).unwrap_or_else(|| {
                        seen.push(hex);
                        seen.len() - 1
                    });
                    format!("{hash}g{number}")
                }
                None => value.to_owned(),
            }
        })
        .collect();
    values.join("\"")
}

fn is_upper_hex(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F'))
}

/// The text after every `marker` in `text`, up to the next `end`.
fn after_each<'a>(text: &'a str, marker: &str, end: char) -> Vec<&'a str> {
    text.split(marker)
        .skip(1)
        .filter_map(|rest| rest.split(end).next())
        .collect()
}

#[test]
fn a_document_renders_to_the_same_svg_page() {
    let result = compile_markdown(DOCUMENT_MD).unwrap();
    let pages: Vec<String> = result
        .svgs
        .iter()
        .map(|svg| number_glyph_ids(svg))
        .collect();
    assert_eq!(pages, [DOCUMENT_SVG]);
}

// The PDF's bytes are not pinned: they hold deflate streams, whose exact bytes
// belong to the compressor. Its readable parts are.
#[test]
fn a_document_renders_to_a_pdf_with_its_link_and_fonts() {
    let pdf = compile_markdown(DOCUMENT_MD).unwrap().pdf;
    let text = String::from_utf8_lossy(&pdf);

    assert!(text.starts_with("%PDF-1.7\n"));
    assert!(text.ends_with("%%EOF"));
    assert_eq!(after_each(&text, "/URI (", ')'), ["https://g.h/"]);
    assert_eq!(text.matches("/Type /Page\n").count(), 1);

    // Each name follows a six-letter subset tag and a `+`.
    let mut fonts: Vec<&str> = after_each(&text, "/BaseFont /", '\n')
        .into_iter()
        .filter_map(|name| name.split_once('+'))
        .map(|(_, font)| font.trim_end_matches("-Identity-H"))
        .collect();
    fonts.sort_unstable();
    fonts.dedup();
    assert_eq!(
        fonts,
        [
            "JetBrainsMono-Regular",
            "NewCM10-Bold",
            "NewCM10-Italic",
            "NewCM10-Regular",
        ]
    );
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    let first = compile_markdown(DOCUMENT_MD).unwrap();
    let second = compile_markdown(DOCUMENT_MD).unwrap();
    assert_eq!(first.svgs, second.svgs);
    assert_eq!(first.pdf, second.pdf);
}

#[test]
fn a_long_document_runs_onto_a_second_page() {
    let result = compile_markdown(&"A line of text.\n\n".repeat(60)).unwrap();
    assert_eq!(result.svgs.len(), 2);
    assert_ne!(result.svgs[0], result.svgs[1]);
    let text = String::from_utf8_lossy(&result.pdf);
    assert_eq!(text.matches("/Type /Page\n").count(), 2);
}

#[test]
fn blank_input_has_no_pages_and_no_pdf() {
    for md in ["", " ", "   \n\t \r\n  "] {
        let result = compile_markdown(md).unwrap();
        assert_eq!(result.svgs, Vec::<String>::new(), "for {md:?}");
        assert_eq!(result.pdf, Vec::<u8>::new(), "for {md:?}");
    }
}

fn refusal(md: &str) -> String {
    match compile_markdown(md) {
        Ok(_) => format!("{md:?} compiled"),
        Err(error) => error.to_string(),
    }
}

// Kept from develop: strong text that ends inside a word translates to a `*`
// that Typst does not read as closing.
#[test]
fn a_refused_document_reports_each_typst_message() {
    assert_eq!(
        refusal("**API**s"),
        "Typst compile failed: unclosed delimiter"
    );
    assert_eq!(
        refusal("**a**b\n\n**c**d"),
        "Typst compile failed: unclosed delimiter\nunclosed delimiter"
    );
}
