//! Markdown Table Generator, `main`'s
//! `src/components/feature/code/MarkdownTableGenerator.tsx`: a grid of cells,
//! a number of rows and columns and an alignment for each column, made into a
//! Markdown table as it is edited. The same grid always gives the same table,
//! so it runs live. It saves the grid, and never the table. A cell that is
//! typed in waits for a pause before the table is built (`setOptionsDebounced`).

mod boxes;
mod grid;

use logic_markdown_table::Table;
use registry::{StorageKey, ToolKey};
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{LiveTypedTextProps, TextOutput};

use self::grid::draw;

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    MarkdownTableGenerator,
    extern "markdown_table_generator" fn MarkdownTableGeneratorEntry() -> ToolView<Generator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn MarkdownTableGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_live_typed_text(LiveTypedTextProps {
        title: ToolKey::MarkdownTableGenerator.tool().name.to_owned(),
        description: Some(
            ToolKey::MarkdownTableGenerator
                .tool()
                .description
                .to_owned(),
        ),
        trigger_label: "Build Table",
        storage_key: StorageKey::MARKDOWN_TABLE_GENERATOR,
        options: draw,
        generate: Table::markdown,
        output: TextOutput {
            label: "Markdown",
            placeholder: "Fill in the cells to build a Markdown table",
        },
    })
}

#[cfg(test)]
mod tests;
