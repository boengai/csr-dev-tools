//! SQL Formatter, `main`'s `src/components/feature/code/SqlFormatter.tsx`: a
//! query laid out clause by clause, indented two spaces or four. Its Dialect
//! select is the one `main` has, and `main`'s formatter reads no dialect: every
//! one formats the same way. It saves its source, dialect and indent, as
//! `main` does. Its output is text in the code field: nothing in it is ever
//! rendered as markup.

mod fields;

use logic_formatter::sql;
use registry::{StorageKey, ToolKey};
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::codec::SelectChoice;
use ui::shells::transformer::{Picks, RowSelect, Selects, TransformerSelectsShellProps};

use fields::Fields;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    SqlFormatter,
    extern "sql_formatter" fn SqlFormatterEntry() -> ToolView<Transformer>
);

/// The Dialect select, then the Indent select: `main`'s order and labels.
const SELECTS: &[RowSelect] = &[
    RowSelect {
        label: "Dialect",
        options: DIALECT_OPTIONS,
        initial: "sql",
        only_while: None,
    },
    RowSelect {
        label: "Indent",
        options: INDENT_OPTIONS,
        initial: "2",
        only_while: None,
    },
];

const DIALECT_OPTIONS: &[SelectChoice] = &[
    SelectChoice {
        value: "sql",
        label: "Standard SQL",
    },
    SelectChoice {
        value: "postgresql",
        label: "PostgreSQL",
    },
    SelectChoice {
        value: "mysql",
        label: "MySQL",
    },
    SelectChoice {
        value: "sqlite",
        label: "SQLite",
    },
    SelectChoice {
        value: "bigquery",
        label: "BigQuery",
    },
];

const INDENT_OPTIONS: &[SelectChoice] = &[
    SelectChoice {
        value: "2",
        label: "2 spaces",
    },
    SelectChoice {
        value: "4",
        label: "4 spaces",
    },
];

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn SqlFormatterEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code_selects_saved::<Fields>(
        TransformerSelectsShellProps {
            title: ToolKey::SqlFormatter.tool().name.to_owned(),
            description: Some(ToolKey::SqlFormatter.tool().description.to_owned()),
            trigger_label: "Format",
            source_label: "SQL Input".to_owned(),
            source_placeholder: "SELECT id, name FROM users WHERE active = 1 ORDER BY name"
                .to_owned(),
            result_label: "Result",
            result_placeholder: "Paste SQL to format it".to_owned(),
            selects: Selects {
                selects: SELECTS,
                note: None,
            },
            compute: COMPUTE,
        },
        StorageKey::SQL_FORMATTER,
    )
}

/// What the entry runs: the source formatted as the selects say.
const COMPUTE: fn(&str, &str) -> Result<String, String> =
    |source, chosen| Ok(format(source, chosen));

/// The indent `main` formats with when the select holds none: two spaces.
const DEFAULT_INDENT: u8 = 2;

/// The source laid out with the dialect and indent the selects hold. The
/// formatter has no failure: any text is SQL to it (`main`'s "Unable to format
/// SQL" is for a failure that cannot happen), and the dialect is passed on as
/// `main` passes it, for the formatter to read as it does.
fn format(source: &str, chosen: &str) -> String {
    let picks = Picks::of(chosen);
    let indent = picks.value(1).parse().unwrap_or(u32::from(DEFAULT_INDENT));
    sql::format(source, picks.value(0), indent)
}

#[cfg(test)]
mod tests;
