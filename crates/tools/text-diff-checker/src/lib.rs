//! Text Diff, `main`'s `src/components/feature/text/TextDiffChecker.tsx`: two
//! texts side by side, and their difference below as you type, line by line
//! with the words that changed marked. Copy takes the unified diff. It saves
//! both texts.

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
    compared(UNABLE, original, modified)
}

/// `main`'s `errorLabel`.
const UNABLE: &str = "Unable to compute diff";

ui::comparison!(logic_diff);

#[cfg(test)]
mod tests;
