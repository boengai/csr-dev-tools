//! Lorem Ipsum Generator, `main`'s
//! `src/components/feature/text/LoremIpsumGenerator.tsx`: placeholder text of a
//! count and a unit. The same options always give the same text, so it runs
//! when the dialog opens and on every change, with no Generate button. It
//! saves its options, and never the text.

mod options;

use logic_lorem_ipsum::{count, generate as lorem};
use registry::{StorageKey, ToolKey};
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{LiveTextProps, TextOutput};

use self::options::{Lorem, draw};

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    LoremIpsumGenerator,
    extern "lorem_ipsum_generator" fn LoremIpsumGeneratorEntry() -> ToolView<Generator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn LoremIpsumGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_live_text(LiveTextProps {
        title: ToolKey::LoremIpsumGenerator.tool().name.to_owned(),
        description: Some(ToolKey::LoremIpsumGenerator.tool().description.to_owned()),
        trigger_label: "Generate",
        storage_key: StorageKey::LOREM_IPSUM_GENERATOR,
        options: draw,
        generate,
        output: TextOutput {
            label: "Lorem ipsum",
            placeholder: "Pick a count and unit to generate text",
        },
    })
}

/// The text of the options. A count out of range is held to it, not rejected:
/// a cleared number box is one. Only a count that is not a number is an error,
/// as in `main`.
fn generate(options: &Lorem) -> Result<String, String> {
    if !options.count.is_finite() {
        return Err("Count must be a number".to_owned());
    }
    Ok(lorem(count(options.count), options.unit, options.opener))
}

#[cfg(test)]
mod tests;
