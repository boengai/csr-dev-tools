use wasm_bindgen::prelude::*;

/// Compute line-level diff between two texts.
/// Returns a JSON array of {added: bool, removed: bool, value: string}.
#[wasm_bindgen]
pub fn diff_lines(old: &str, new: &str) -> JsValue {
    to_js(&logic_diff::diff_lines(old, new))
}

/// Compute word-level diff between two strings.
/// Returns a JSON array of {added: bool, removed: bool, value: string}.
#[wasm_bindgen]
pub fn diff_words(old_line: &str, new_line: &str) -> JsValue {
    to_js(&logic_diff::diff_words(old_line, new_line))
}

/// Create unified diff format string.
#[wasm_bindgen]
pub fn create_unified_diff(old: &str, new: &str, context: u32) -> String {
    logic_diff::create_unified_diff(old, new, context)
}

fn to_js(changes: &[logic_diff::DiffChange]) -> JsValue {
    serde_wasm_bindgen::to_value(changes)
        .unwrap_or_else(|error| wasm_bindgen::throw_str(&format!("{error:?}")))
}

// `diff_lines` and `diff_words` return a `JsValue`, which only exists on
// wasm32, so they have no native test.
#[cfg(test)]
mod tests {
    #[test]
    fn create_unified_diff_passes_both_texts_and_the_context_on() {
        assert_eq!(
            super::create_unified_diff("a\nb\nc\n", "a\nb\nx\n", 1),
            "--- text\n+++ text\n@@ -2,2 +2,2 @@\n b\n-c\n+x\n"
        );
    }
}
