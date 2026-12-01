//! Word Counter, `main`'s `src/components/feature/text/WordCounter.tsx`: the
//! source text's counts, one row each. It saves its source, as `main` does.

use logic_word_counter::count_text_stats;
use registry::{StorageKey, ToolKey};
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::TransformerShellProps;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    WordCounter,
    extern "word_counter" fn WordCounterEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn WordCounterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_textarea_saved(
        TransformerShellProps {
            title: ToolKey::WordCounter.tool().name.to_owned(),
            description: Some(ToolKey::WordCounter.tool().description.to_owned()),
            trigger_label: "Count Words",
            source_label: "Text".to_owned(),
            source_placeholder: "Enter or paste your text here...".to_owned(),
            result_label: "Statistics".to_owned(),
            result_placeholder: "Enter or paste text to count its words".to_owned(),
            compute: |source| Ok(statistics(source)),
        },
        StorageKey::WORD_COUNTER,
    )
}

/// A row per count. The counts are read, not pasted elsewhere: no Copy per
/// row.
fn statistics(source: &str) -> Vec<Field> {
    let stats = count_text_stats(source);
    [
        ("Characters", stats.characters.to_string()),
        (
            "Characters (no spaces)",
            stats.characters_no_spaces.to_string(),
        ),
        ("Words", stats.words.to_string()),
        ("Sentences", stats.sentences.to_string()),
        ("Paragraphs", stats.paragraphs.to_string()),
        ("Lines", stats.lines.to_string()),
        ("Reading Time", stats.reading_time),
        ("Speaking Time", stats.speaking_time),
    ]
    .into_iter()
    .map(|(label, value)| Field::new(label, value).without_copy())
    .collect()
}

#[cfg(test)]
mod tests;
