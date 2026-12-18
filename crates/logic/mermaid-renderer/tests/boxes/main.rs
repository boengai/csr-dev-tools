//! The `box` rule: which boxes become a `rect`, what colour and title the rect
//! takes, and what stays as written. `box_fixes.json` holds the larger list.

use logic_mermaid_renderer::{Rule, suggest_fix};

mod header;
mod statements;

pub(crate) const BOX_ERROR: &str = "Parse error on line 8: Expecting 'SPACE', 'NEWLINE', 'end', 'participant', 'participant_actor', 'destroy', got 'ACTOR'";

/// What the Auto-fix offers for `code`, which is never `code` itself.
pub(crate) fn fixed(code: &str, error: &str) -> Option<(Rule, String)> {
    let fix = suggest_fix(code, error)?;
    assert_ne!(
        fix.source, code,
        "{code:?} was offered a fix that changes nothing"
    );
    Some((fix.rule, fix.source))
}

/// The source the `box` rule rewrites `code` to, if it does.
pub(crate) fn rewritten(code: &str) -> Option<String> {
    fixed(code, "boom").and_then(|(rule, source)| (rule == Rule::BoxWithMessages).then_some(source))
}

pub(crate) fn one_box(header: &str) -> String {
    let header = format!("box {header}").trim_end().to_owned();
    format!("sequenceDiagram\n    {header}\n        A->>B: msg\n    end")
}
