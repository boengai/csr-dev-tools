//! A long source is read once, not once per line: the Auto-fix is worked out on
//! the page's own thread. Read once per line, these would run for minutes.

use logic_mermaid_renderer::suggest_fix;

const MANY: usize = 100_000;

#[test]
fn a_long_source_is_answered_at_once() {
    let blank = "\n".repeat(MANY);
    let sources = [
        (format!("{blank}x"), "boom"),
        (format!("sequenceDiagram{blank}x"), "boom"),
        (format!("sequenceDiagram\nA{blank}--> {blank}x y"), "boom"),
        (format!("sequenceDiagram\n{}", "box\n".repeat(MANY)), "boom"),
        (
            format!("sequenceDiagram\n{}", "box T\nNote over A\n".repeat(MANY)),
            "boom",
        ),
        (
            format!(
                "sequenceDiagram\n{}",
                "box T; A->>B: hi; end; ".repeat(MANY)
            ),
            "boom",
        ),
        (
            format!(
                "sequenceDiagram\n{}{}",
                "box T\n".repeat(MANY),
                "end\n".repeat(MANY)
            ),
            "boom",
        ),
        (
            format!("sequenceDiagram\n{}", "participant A as B\n".repeat(MANY)),
            "boom",
        ),
        (blank, "No diagram type detected"),
    ];
    for (code, error) in &sources {
        let _ = suggest_fix(code, error);
    }
    let said = "expecting 'end' got ".repeat(MANY);
    let _ = suggest_fix("sequenceDiagram\nbox\nend", &said);
}
