//! The rows a ported Tool owns in the byte check (`docs/quality/gates.md` →
//! "Byte ceilings"): its stamped page and its own wasm module.

use std::collections::BTreeSet;

use crate::Finding;
use crate::bytes::Rows;

/// A Tool's entry (ADR-0035 §7): its key in Pascal case, plus `Entry`.
fn entry_name(key: &str) -> String {
    let mut name: String = key
        .split('-')
        .flat_map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_ascii_uppercase())
                .into_iter()
                .chain(chars)
        })
        .collect();
    name.push_str("Entry");
    name
}

/// The rows a Tool's own PR adds: its page and its module.
pub fn tool_rows(key: &str) -> [String; 2] {
    [
        format!("page:/tools/{key}"),
        format!("wasm:{}", entry_name(key)),
    ]
}

/// Every ported Tool emits its own wasm module (ADR-0035 §7), and the build
/// holds its stamped page (`gates.md` → "Definition of done", 7). A Tool whose
/// code landed in main has no module row; one the stamper missed has no page row.
pub fn check_tool_rows(ported: &BTreeSet<String>, rows: &Rows) -> Vec<Finding> {
    let mut findings = Vec::new();
    for key in ported {
        let [page, module] = tool_rows(key);
        if !rows.contains_key(&module) {
            let message = format!(
                "emits no wasm module for `{}`: its code is in main, so its loader is missing or not split",
                entry_name(key)
            );
            findings.push(Finding::new("tool-module", key, 0, message));
        }
        if !rows.contains_key(&page) {
            let route = page.trim_start_matches("page:");
            let message = format!("the build has no stamped page at {route}/index.html");
            findings.push(Finding::new("tool-page", key, 0, message));
        }
    }
    findings
}
