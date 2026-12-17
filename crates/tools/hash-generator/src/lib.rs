//! Hash Generator, `main`'s
//! `src/components/feature/security/HashGenerator.tsx`: the digest of a text,
//! under the algorithm chosen. It saves nothing: people hash passwords and
//! secrets here.

use logic_hash::{ALGORITHM_NAMES, Algorithm, DEFAULT_ALGORITHM, hash};
use registry::ToolKey;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Choice, TransformerChoiceShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    HashGenerator,
    extern "hash_generator" fn HashGeneratorEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn HashGeneratorEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_textarea_choice(TransformerChoiceShellProps {
        title: ToolKey::HashGenerator.tool().name.to_owned(),
        description: Some(ToolKey::HashGenerator.tool().description.to_owned()),
        trigger_label: "Generate Hash",
        source_label: "Text to hash".to_owned(),
        source_placeholder: "Enter text to hash...".to_owned(),
        result_placeholder: "Enter text to see its hash".to_owned(),
        choice: Choice {
            name: "algorithm",
            options: &ALGORITHM_NAMES,
            initial: DEFAULT_ALGORITHM,
            result_label: |algorithm| format!("{algorithm} Hash"),
        },
        compute: hash_text,
    })
}

/// The digest of the text, whole as typed: `main` hashes the source untrimmed.
fn hash_text(source: &str, algorithm: &str) -> Result<String, String> {
    let algorithm =
        Algorithm::from_name(algorithm).ok_or_else(|| format!("Unknown algorithm: {algorithm}"))?;
    Ok(hash(source, algorithm))
}

#[cfg(test)]
mod tests;
