//! UUID Generator, `main`'s `src/components/feature/generator/UuidGenerator.tsx`:
//! random version 4 UUIDs, a count of them. It saves its count, and never
//! what it generated.

mod options;

use dioxus::prelude::*;
use logic_uuid::{count, uuid_v4};
use registry::{StorageKey, ToolKey};
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{GeneratorProps, ListOutput};

use self::options::{Uuid, draw};

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    UuidGenerator,
    extern "uuid_generator" fn UuidGeneratorEntry() -> ToolView<Generator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
pub fn UuidGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_random_list(GeneratorProps {
        title: ToolKey::UuidGenerator.tool().name.to_owned(),
        description: Some(ToolKey::UuidGenerator.tool().description.to_owned()),
        trigger_label: "Generate",
        storage_key: StorageKey::UUID_GENERATOR,
        options: draw,
        generate,
        generate_label: "Generate",
        output: ListOutput {
            label: "UUIDs",
            item_label: "UUID",
            placeholder: "Press Generate to create UUIDs",
        },
    })
}

/// A UUID for each of the count, from the browser's random bytes. A count out
/// of range is held to it, not rejected: a cleared number box is one. Only a
/// count that is not a number is an error, as in `main`.
fn generate(options: &Uuid) -> Result<Vec<String>, String> {
    generate_from(options, random_bytes)
}

/// [`generate`] from the bytes `next` gives, 16 for each UUID.
fn generate_from(
    options: &Uuid,
    mut next: impl FnMut() -> Result<[u8; 16], platform::Error>,
) -> Result<Vec<String>, String> {
    if !options.count.is_finite() {
        return Err("Count must be a number".to_owned());
    }
    (0..count(options.count))
        .map(|_| next().map(uuid_v4))
        .collect::<Result<_, platform::Error>>()
        .map_err(|_| "Unable to generate with these options".to_owned())
}

/// 16 random bytes, from `crypto.getRandomValues`.
fn random_bytes() -> Result<[u8; 16], platform::Error> {
    let mut bytes = [0_u8; 16];
    platform::random::fill(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests;
