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
    assert!(result.pdf.len() > 1000, "expected substantive PDF bytes, got {}", result.pdf.len());

    let svg = result.svgs.first().expect("first page should exist");
    assert!(svg.contains("<svg"), "page should be valid SVG");
    assert!(svg.len() > 2000, "expected substantive SVG for multi-section doc");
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
