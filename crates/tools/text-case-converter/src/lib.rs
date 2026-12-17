//! Text Case Converter, `main`'s
//! `src/components/feature/text/TextCaseConverter.tsx`: the source text in
//! eleven cases, one row each. It saves its source, as `main` does.

use logic_text_case::{
    camel_case, constant_case, dot_case, kebab_case, lower_case, pascal_case, path_case,
    sentence_case, snake_case, title_case, upper_case,
};
use registry::{StorageKey, ToolKey};
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::TransformerShellProps;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    TextCaseConverter,
    extern "text_case_converter" fn TextCaseConverterEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn TextCaseConverterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_textarea_saved(
        TransformerShellProps {
            title: ToolKey::TextCaseConverter.tool().name.to_owned(),
            description: Some(ToolKey::TextCaseConverter.tool().description.to_owned()),
            trigger_label: "Convert Text Case",
            source_label: "Source".to_owned(),
            source_placeholder: "Enter text to convert...".to_owned(),
            result_label: "Results".to_owned(),
            result_placeholder: "Enter text to see it in every case".to_owned(),
            compute: |source| Ok(cases(source)),
        },
        StorageKey::TEXT_CASE_CONVERTER,
    )
}

/// A case: the source written in it.
type Case = fn(&str) -> String;

/// The case each row is in, and the source written in it, in `main`'s order.
const CASES: [(&str, Case); 11] = [
    ("camelCase", camel_case),
    ("PascalCase", pascal_case),
    ("snake_case", snake_case),
    ("kebab-case", kebab_case),
    ("CONSTANT_CASE", constant_case),
    ("Title Case", title_case),
    ("Sentence case", sentence_case),
    ("UPPERCASE", upper_case),
    ("lowercase", lower_case),
    ("dot.case", dot_case),
    ("path/case", path_case),
];

/// A row per case. Any text converts, so there is no error to show.
fn cases(source: &str) -> Vec<Field> {
    CASES
        .iter()
        .map(|(label, convert)| Field::new(*label, convert(source)))
        .collect()
}

#[cfg(test)]
mod tests;
