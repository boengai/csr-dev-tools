//! HMAC Generator, `main`'s
//! `src/components/feature/security/HmacGenerator.tsx`: the HMAC of a message
//! under a secret key, by the hash and the encoding chosen. It saves nothing:
//! the key is a secret.

use logic_hmac::{
    ALGORITHM_NAMES, Algorithm, DEFAULT_ALGORITHM, DEFAULT_ENCODING, ENCODING_NAMES, Encoding,
    generate,
};
use registry::ToolKey;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::{Choice, KeyField, TransformerKeyedShellProps};

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    HmacGenerator,
    extern "hmac_generator" fn HmacGeneratorEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn HmacGeneratorEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_textarea_keyed(TransformerKeyedShellProps {
        title: ToolKey::HmacGenerator.tool().name.to_owned(),
        description: Some(ToolKey::HmacGenerator.tool().description.to_owned()),
        trigger_label: "Generate HMAC",
        source_label: "Message to sign".to_owned(),
        source_placeholder: "Enter message to sign...".to_owned(),
        result_placeholder: "Enter a message and a secret key to sign it".to_owned(),
        key: KeyField {
            label: "Secret key",
            name: "hmac-secret-key",
            placeholder: "Enter secret key...",
        },
        choices: [
            Choice {
                name: "algorithm",
                options: &ALGORITHM_NAMES,
                initial: DEFAULT_ALGORITHM,
                result_label: |algorithm| format!("HMAC-{algorithm}"),
            },
            Choice {
                name: "encoding",
                options: &ENCODING_NAMES,
                initial: DEFAULT_ENCODING,
                result_label: |encoding| format!("({encoding})"),
            },
        ],
        compute: sign,
    })
}

/// The HMAC of the message, whole as typed: `main` signs the source and the key
/// untrimmed.
fn sign(message: &str, key: &str, [algorithm, encoding]: [&str; 2]) -> Result<String, String> {
    let algorithm =
        Algorithm::from_name(algorithm).ok_or_else(|| format!("Unknown algorithm: {algorithm}"))?;
    let encoding =
        Encoding::from_name(encoding).ok_or_else(|| format!("Unknown encoding: {encoding}"))?;
    Ok(generate(message, key, algorithm, encoding))
}

#[cfg(test)]
mod tests;
