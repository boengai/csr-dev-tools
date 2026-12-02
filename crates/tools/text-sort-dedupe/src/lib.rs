//! Text Sort & Dedupe, `main`'s
//! `src/components/feature/text/TextSortDedupe.tsx`: the source's lines,
//! trimmed, deduplicated and sorted as the controls say. It saves its source
//! and its controls, as `main` does.

use std::cmp::Ordering;

use logic_text_sort::{SortMode, SortOptions, count_lines, sort_and_process_text};
use registry::{StorageKey, ToolKey};
use serde::{Deserialize, Serialize};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::codec::SelectChoice;
use ui::shells::transformer::{
    Options, OptionsSelect, Picked, Stored, TransformerOptionsShellProps,
};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    TextSortDedupe,
    extern "text_sort_dedupe" fn TextSortDedupeEntry() -> ToolView<Transformer>
);

/// The sorts, in the order `main`'s select lists them.
const SORTS: [SelectChoice; 5] = [
    SelectChoice {
        value: "az",
        label: "A → Z",
    },
    SelectChoice {
        value: "za",
        label: "Z → A",
    },
    SelectChoice {
        value: "length-asc",
        label: "Length ↑",
    },
    SelectChoice {
        value: "length-desc",
        label: "Length ↓",
    },
    SelectChoice {
        value: "numeric",
        label: "Numeric",
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn TextSortDedupeEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_textarea_options_saved::<Fields>(
        TransformerOptionsShellProps {
            title: ToolKey::TextSortDedupe.tool().name.to_owned(),
            description: Some(ToolKey::TextSortDedupe.tool().description.to_owned()),
            trigger_label: "Sort",
            source_label: "Input (one item per line)".to_owned(),
            source_placeholder: "banana\napple\ncherry\napple".to_owned(),
            result_label: "Sorted lines",
            result_placeholder: "Paste lines to sort and dedupe them".to_owned(),
            options: Options {
                select: OptionsSelect {
                    label: "Sort",
                    options: &SORTS,
                    initial: SortMode::Az.key(),
                },
                toggles: &["Dedupe", "No Empty", "Trim"],
                note,
            },
            compute: |source, chosen| Ok(sort(source, chosen)),
        },
        StorageKey::TEXT_SORT_DEDUPE,
    )
}

/// The note beside the toggles: how many lines the source had, and how many
/// are left.
fn note(source: &str, output: &str) -> String {
    format!("{} → {} lines", count_lines(source), count_lines(output))
}

/// What the Tool saves: `main`'s `TextSortInput`, in the order it saves it.
#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Fields {
    remove_duplicates: bool,
    remove_empty: bool,
    sort_mode: SortMode,
    source: String,
    trim_lines: bool,
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        let on = [self.remove_duplicates, self.remove_empty, self.trim_lines];
        (self.source, Some(Picked::encode(self.sort_mode.key(), &on)))
    }

    fn of(source: &str, chosen: &str) -> Self {
        let options = options_of(Picked::of(chosen));
        Self {
            remove_duplicates: options.remove_duplicates,
            remove_empty: options.remove_empty,
            sort_mode: options.sort_mode,
            source: source.to_owned(),
            trim_lines: options.trim_lines,
        }
    }
}

/// What the row has chosen, as the logic takes it. A sort that is none of the
/// five is the first, as a saved one that is none of them is.
fn options_of(picked: Picked) -> SortOptions {
    SortOptions {
        remove_duplicates: picked.is_on(0),
        remove_empty: picked.is_on(1),
        sort_mode: SortMode::from_key(picked.option()).unwrap_or_default(),
        trim_lines: picked.is_on(2),
    }
}

/// `a.localeCompare(b)`, which is the browser's. Where there is none (the
/// native tests) lines go by their code points.
fn locale_order(a: &str, b: &str) -> Ordering {
    platform::locale::compare(a, b).unwrap_or_else(|_| a.cmp(b))
}

/// The lines of the source, as `main`'s `sortAndProcessText` makes them.
fn sort(source: &str, chosen: &str) -> String {
    sort_and_process_text(source, options_of(Picked::of(chosen)), locale_order).output
}

#[cfg(test)]
mod tests;
