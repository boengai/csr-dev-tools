//! English text still hyphenates. The preamble justifies paragraphs, which
//! turns hyphenation on, and every document is in Typst's default language,
//! `en`: the one hyphenation table the Typst worker needs (issue 1188).

use logic_pdf::compile_markdown;

/// The glyphs a page draws, in order.
fn glyphs(svg: &str) -> Vec<&str> {
    svg.split("xlink:href=\"#")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn an_english_paragraph_breaks_words_with_hyphens() {
    // A document that is a hyphen alone draws one glyph.
    let alone = compile_markdown("\\-").unwrap();
    let hyphen = glyphs(&alone.svgs[0]);
    assert_eq!(hyphen.len(), 1);

    // No hyphen is written here, so one on the page is a line break's.
    let paragraph = compile_markdown(&"incomprehensibilities ".repeat(60)).unwrap();
    assert!(glyphs(&paragraph.svgs[0]).contains(&hyphen[0]));
}
