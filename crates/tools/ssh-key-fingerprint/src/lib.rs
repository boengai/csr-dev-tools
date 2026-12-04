//! SSH Key Fingerprint, `main`'s `src/components/feature/security/SshKeyFingerprint.tsx`
//! over `src/utils/ssh-fingerprint.ts`: an SSH public key read into its type, its size, its
//! comment and its two fingerprints, one row each. It saves nothing, and the key is
//! untrusted text that the reading bounds and the rows show as text, never as markup.

use logic_ssh_fingerprint::{SshKeyInfo, analyze};
use registry::ToolKey;
use ui::components::field_list::Field;
use ui::entry::{ToolEntry, ToolView, Transformer};
use ui::shells::transformer::TransformerShellProps;

pub static ENTRY: ToolEntry<Transformer> = ui::tool_entry!(
    SshKeyFingerprint,
    extern "ssh_key_fingerprint" fn SshKeyFingerprintEntry() -> ToolView<Transformer>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn SshKeyFingerprintEntry((): ()) -> ToolView<Transformer> {
    ToolView::transformer_code(TransformerShellProps {
        title: ToolKey::SshKeyFingerprint.tool().name.to_owned(),
        description: Some(ToolKey::SshKeyFingerprint.tool().description.to_owned()),
        trigger_label: "Analyze SSH Key",
        source_label: "SSH public key".to_owned(),
        source_placeholder: "ssh-ed25519 AAAA... user@host".to_owned(),
        result_label: "Key details".to_owned(),
        result_placeholder: "Paste an SSH public key to see its fingerprints".to_owned(),
        compute: key_rows,
    })
}

/// The rows `main` makes of a key, or why it makes none.
fn key_rows(source: &str) -> Result<Vec<Field>, String> {
    let key = analyze(source).map_err(|failure| failure.to_string())?;
    Ok(rows(key))
}

/// A row each for the type, the size, the comment (`(none)`, with nothing to copy, for
/// none), and the two fingerprints.
fn rows(key: SshKeyInfo) -> Vec<Field> {
    let comment = if key.comment.is_empty() {
        Field::new("Comment", "(none)").without_copy()
    } else {
        Field::new("Comment", key.comment)
    };
    vec![
        Field::new("Key Type", key.key_type),
        Field::new("Bit Size", key.bits.to_string()),
        comment,
        Field::new("SHA256", key.sha256),
        Field::new("MD5 (legacy)", key.md5),
    ]
}

#[cfg(test)]
mod tests;
