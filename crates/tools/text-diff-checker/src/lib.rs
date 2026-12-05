//! Text Diff, `main`'s `src/components/feature/text/TextDiffChecker.tsx`: two
//! texts side by side, and their difference below as you type, line by line
//! with the words that changed marked. Copy takes the unified diff. It saves
//! both texts.

mod view;

use logic_diff::{MAX_BYTES, MAX_LINES, TooLarge, compare};
use registry::{StorageKey, ToolKey};
use ui::entry::{Comparator, ToolEntry, ToolView};
use ui::shells::comparator::{ComparatorShellProps, Diff};

pub static ENTRY: ToolEntry<Comparator> = ui::tool_entry!(
    TextDiffChecker,
    extern "text_diff_checker" fn TextDiffCheckerEntry() -> ToolView<Comparator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn TextDiffCheckerEntry((): ()) -> ToolView<Comparator> {
    ToolView::comparator_saved(
        ComparatorShellProps {
            // `main` titles the Tool "Text Diff Checker", though the tile says
            // "Text Diff".
            title: "Text Diff Checker".to_owned(),
            description: Some(ToolKey::TextDiffChecker.tool().description.to_owned()),
            trigger_label: "Compare",
            original_placeholder: "Paste original text here...".to_owned(),
            modified_placeholder: "Paste modified text here...".to_owned(),
            compute: diff,
        },
        StorageKey::TEXT_DIFF,
    )
}

/// `main`'s `compute`: the side-by-side rows and the unified diff of the two
/// texts. Texts too large to compare are an input error, in the status slot
/// under `main`'s `errorLabel`.
fn diff(original: &str, modified: &str) -> Result<Diff, String> {
    let compared = compare(original, modified).map_err(too_large)?;
    Ok(view::diff_of(compared))
}

fn too_large(limit: TooLarge) -> String {
    match limit {
        TooLarge::Bytes => format!(
            "{UNABLE} — the two texts together are over {} MiB",
            MAX_BYTES / (1024 * 1024)
        ),
        TooLarge::Lines => format!(
            "{UNABLE} — the two texts together are over {} lines",
            thousands(MAX_LINES)
        ),
    }
}

/// `main`'s `errorLabel`.
const UNABLE: &str = "Unable to compute diff";

/// `n` with a comma between thousands.
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut grouped = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

#[cfg(test)]
mod tests;
