//! Password Generator, `main`'s
//! `src/components/feature/generator/PasswordGenerator.tsx`: random passwords
//! of a length, from the character sets turned on. It saves its options, and
//! never what it generated.

mod options;

use dioxus::prelude::*;
use logic_password::{count, generate as password};
use registry::{StorageKey, ToolKey};
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{GeneratorProps, ListOutput};

use self::options::{Password, draw};

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    PasswordGenerator,
    extern "password_generator" fn PasswordGeneratorEntry() -> ToolView<Generator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn PasswordGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_random_list(GeneratorProps {
        title: ToolKey::PasswordGenerator.tool().name.to_owned(),
        description: Some(ToolKey::PasswordGenerator.tool().description.to_owned()),
        trigger_label: "Generate",
        storage_key: StorageKey::PASSWORD_GENERATOR,
        options: draw,
        generate,
        generate_label: "Generate",
        output: ListOutput {
            label: "Passwords",
            item_label: "password",
            placeholder: "Press Generate to create passwords",
        },
    })
}

/// A password for each of the count, from the browser's random numbers. A
/// length and a count out of range are held to it, not rejected: a cleared
/// number box is one.
fn generate(options: &Password) -> Result<Vec<String>, String> {
    generate_from(options, random_number)
}

/// [`generate`] from the numbers `next` gives.
fn generate_from(
    options: &Password,
    mut next: impl FnMut() -> Result<u32, platform::Error>,
) -> Result<Vec<String>, String> {
    let sets = options.sets();
    if sets.is_empty() {
        return Err("Pick at least one character set".to_owned());
    }
    (0..count(options.count))
        .map(|_| password(options.length, &sets, &mut next))
        .collect::<Result<_, platform::Error>>()
        .map_err(|_| "Unable to generate with these options".to_owned())
}

/// A random number up to 2³².
fn random_number() -> Result<u32, platform::Error> {
    let mut bytes = [0_u8; 4];
    platform::random::fill(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests;
