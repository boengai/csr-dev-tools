//! JSON Diff, `main`'s `src/components/feature/data/JsonDiffChecker.tsx`: two
//! JSON texts side by side, and their difference below as you type. Each text
//! is read as JSON first and written back with its keys sorted, its arrays
//! sorted and two spaces of indent, so the diff is of what the JSON says and
//! not of how it was written. Copy takes the unified diff. It saves both texts.

use logic_diff::MAX_BYTES;
use logic_json_tools::{NormalizeError, get_json_diff_error, normalize_json_within};
use registry::{StorageKey, ToolKey};
use ui::entry::{Comparator, ToolEntry, ToolView};
use ui::shells::comparator::{ComparatorShellProps, Diff, Over, too_large};
use ui::text::trim_js;

pub static ENTRY: ToolEntry<Comparator> = ui::tool_entry!(
    JsonDiffChecker,
    extern "json_diff_checker" fn JsonDiffCheckerEntry() -> ToolView<Comparator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn JsonDiffCheckerEntry((): ()) -> ToolView<Comparator> {
    ToolView::comparator_saved(
        ComparatorShellProps {
            title: "JSON Diff Checker".to_owned(),
            description: Some(ToolKey::JsonDiffChecker.tool().description.to_owned()),
            trigger_label: "Compare",
            original_placeholder: r#"{"key": "paste JSON here..."}"#.to_owned(),
            modified_placeholder: r#"{"key": "paste JSON here..."}"#.to_owned(),
            compute: diff,
        },
        StorageKey::JSON_DIFF,
    )
}

/// `main`'s `compute`: both texts checked as JSON, Original first, and the
/// first that is not is the input error, in the status slot. Each is then
/// normalized, a blank one to nothing, and the two compared. Texts over the
/// bounds of the comparison are refused before they are read: `main` reads
/// any size, and a tab that reads tens of megabytes of JSON stops.
fn diff(original: &str, modified: &str) -> Result<Diff, String> {
    if original.len() + modified.len() > MAX_BYTES {
        return Err(too_large(UNABLE, Over::Bytes(MAX_BYTES)));
    }
    if let Some(error) = get_json_diff_error(original, "Original")
        .or_else(|| get_json_diff_error(modified, "Modified"))
    {
        return Err(error);
    }
    compared(FORMATTED, &normalized(original)?, &normalized(modified)?)
}

/// `main`'s `normalizeJson` of a text, or nothing for a blank one (as
/// JavaScript's `trim` reads blank, which is not Rust's). The text it writes is
/// at most the bytes the comparison takes: indent makes it many times the
/// input's, and it is refused as it is written, not after it has filled the
/// memory.
fn normalized(text: &str) -> Result<String, String> {
    if trim_js(text).is_empty() {
        return Ok(String::new());
    }
    normalize_json_within(text, MAX_BYTES).map_err(|error| match error {
        NormalizeError::Invalid(reason) => reason,
        NormalizeError::TooLong => too_large(FORMATTED, Over::Bytes(MAX_BYTES)),
        NormalizeError::TooMuchWork => TOO_MUCH_SORTING.to_owned(),
    })
}

/// `main`'s `errorFallback`.
const UNABLE: &str = "Unable to compute JSON diff";

/// What is said when arrays nested deep write a long text again at each level
/// to sort by, which is more work than the text is worth.
const TOO_MUCH_SORTING: &str =
    "Unable to compute JSON diff — its arrays are nested too deep to sort for texts this long";

/// What is said when it is the texts as written back, with their indent, that
/// are too much to compare, and not the texts as they were entered.
const FORMATTED: &str = "Unable to compute JSON diff once formatted";

ui::comparison!(logic_diff);

#[cfg(test)]
mod tests;
