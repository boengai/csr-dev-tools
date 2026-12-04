//! RSA Key Generator, `main`'s
//! `src/components/feature/security/RsaKeyGenerator.tsx`: an RSA-OAEP key pair
//! from the browser's `crypto.subtle` (`platform::crypto`), as the PEM of a
//! public key and a private key to copy or download. It saves the key size and
//! never a key: the pair lives in the shell's output, which is dropped when the
//! dialog closes, and nothing here logs or stores one.

mod options;

use std::future::Future;

use dioxus::prelude::*;
use logic_rsa::{PRIVATE_LABEL, PUBLIC_LABEL, key_bits, pem};
use platform::crypto::{RsaKeyPair, generate_rsa_oaep_key_pair};
use registry::{StorageKey, ToolKey};
use ui::entry::{Generator, ToolEntry, ToolView};
use ui::shells::generator::{FilesOutput, FilesProps, GeneratorFile, Making};

use self::options::{Options, draw};

pub static ENTRY: ToolEntry<Generator> = ui::tool_entry!(
    RsaKeyGenerator,
    extern "rsa_key_generator" fn RsaKeyGeneratorEntry() -> ToolView<Generator>
);

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn RsaKeyGeneratorEntry((): ()) -> ToolView<Generator> {
    ToolView::generator_random_files(FilesProps::<Options> {
        title: ToolKey::RsaKeyGenerator.tool().name.to_owned(),
        description: Some(ToolKey::RsaKeyGenerator.tool().description.to_owned()),
        trigger_label: "Generate RSA Key Pair",
        storage_key: StorageKey::RSA_KEY_GENERATOR,
        options: draw,
        generate,
        generate_label: "Generate key pair",
        output: FilesOutput {
            placeholder: "Press Generate to create a key pair",
        },
    })
}

/// What `main` tells a page with no `crypto.subtle`.
const INSECURE: &str = "RSA key generation requires a secure context (HTTPS)";

/// What `main` tells of a key the browser could not make.
const FAILED: &str = "Key generation failed. Please try again.";

const PEM_MIME: &str = "application/x-pem-file";

/// A key pair for the options, some time later.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the shell hands a run that waits its options owned (`GenerateFiles`), as the run outlives the call"
)]
fn generate(options: Options) -> Making<Vec<GeneratorFile>> {
    Box::pin(keys(options.key_size, generate_rsa_oaep_key_pair))
}

/// The files of the key pair `make` gives for `size`. The size is checked
/// first, so a size that is not offered asks the browser for nothing.
async fn keys<F, Fut>(size: f64, make: F) -> Result<Vec<GeneratorFile>, String>
where
    F: FnOnce(u32) -> Fut,
    Fut: Future<Output = Result<RsaKeyPair, platform::Error>>,
{
    let bits = key_bits(size)?;
    let pair = make(bits).await.map_err(|error| match error {
        platform::Error::Unsupported => INSECURE.to_owned(),
        _ => FAILED.to_owned(),
    })?;
    Ok(vec![
        file(
            "public.pem",
            "Public key (SPKI)",
            pem(&pair.public_spki, PUBLIC_LABEL),
        ),
        file(
            "private.pem",
            "Private key (PKCS#8)",
            pem(&pair.private_pkcs8, PRIVATE_LABEL),
        ),
    ])
}

fn file(filename: &str, label: &str, value: String) -> GeneratorFile {
    GeneratorFile {
        filename: filename.to_owned(),
        label: label.to_owned(),
        mime_type: PEM_MIME,
        value,
    }
}

#[cfg(test)]
mod tests;
