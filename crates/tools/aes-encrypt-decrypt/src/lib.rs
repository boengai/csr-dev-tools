//! AES Encrypt/Decrypt, `main`'s
//! `src/components/feature/security/AesEncryptDecrypt.tsx`: text encrypted
//! under a password with AES-GCM into a Base64 blob, and a blob decrypted
//! again. It saves the open mode and nothing else: the text and the password
//! are secrets, so no source is saved (`main`'s `persistSource: false`), and
//! the password is dropped when the Tool closes.
//!
//! The key derivation and the cipher are the browser's (`platform::crypto`,
//! ADR-0033); the blob, its two versions and their Base64 are `logic-aes`.

mod browser;

use std::future::Future;

use logic_aes::{Failed, decrypt, encrypt};
use registry::{StorageKey, ToolKey};
use ui::entry::{Codec, ToolEntry, ToolView};
use ui::shells::codec::{AsyncMode, CodecPassword, CodecPasswordProps, Waiting};

use self::browser::Browser;

pub static ENTRY: ToolEntry<Codec> = ui::tool_entry!(
    AesEncryptDecrypt,
    extern "aes_encrypt_decrypt" fn AesEncryptDecryptEntry() -> ToolView<Codec>
);

/// What `main` throws for an encryption that gave nothing.
const ENCRYPTION_FAILED: &str = "Encryption failed";
/// What `main` throws for a decryption that gave nothing: a wrong password, a
/// blob that was cut or changed, and text that is not a blob alike.
const DECRYPTION_FAILED: &str = "Decryption failed — incorrect password or corrupted data";

const MODES: &[AsyncMode] = &[
    AsyncMode {
        key: "encrypt",
        label: "Encrypt",
        source_label: "Plaintext",
        source_placeholder: "Enter plaintext to encrypt...",
        result_label: "Encrypted Output",
        result_placeholder: "Enter text and a password to encrypt it",
        // Plaintext and ciphertext are sensitive: never written to localStorage.
        source_key: None,
        convert: encrypt_with,
    },
    AsyncMode {
        key: "decrypt",
        label: "Decrypt",
        source_label: "Encrypted Base64",
        source_placeholder: "Paste encrypted Base64 string...",
        result_label: "Decrypted Output",
        result_placeholder: "Paste the encrypted Base64 and its password to decrypt it",
        source_key: None,
        convert: decrypt_with,
    },
];

static PASSWORD: CodecPassword = CodecPassword {
    label: "Password",
    name: "dialog-password",
    placeholder: "Enter password...",
    only_in: None,
};

#[expect(non_snake_case, reason = "ADR-0035 §7 names the entry so")]
fn AesEncryptDecryptEntry((): ()) -> ToolView<Codec> {
    ToolView::codec_password(CodecPasswordProps {
        description: Some(ToolKey::AesEncryptDecrypt.tool().description),
        mode_key: StorageKey::AES_MODE,
        modes: MODES,
        password: &PASSWORD,
    })
}

fn encrypt_with(source: String, password: String) -> Waiting {
    convert(
        source,
        password,
        ENCRYPTION_FAILED,
        |source, password| async move { encrypt(&Browser, &source, &password).await },
    )
}

fn decrypt_with(source: String, password: String) -> Waiting {
    convert(
        source,
        password,
        DECRYPTION_FAILED,
        |source, password| async move { decrypt(&Browser, &source, &password).await },
    )
}

/// `main`'s `compute`: a half-filled form is no error, it waits for the
/// password (the empty state); a failure of any kind is the one status of the
/// mode, and nothing else comes out.
fn convert<F>(
    source: String,
    password: String,
    failure: &'static str,
    run: impl FnOnce(String, String) -> F + 'static,
) -> Waiting
where
    F: Future<Output = Result<String, Failed>> + 'static,
{
    Box::pin(async move {
        if password.is_empty() {
            return Ok(String::new());
        }
        run(source, password)
            .await
            .map_err(|Failed| failure.to_owned())
    })
}

#[cfg(test)]
mod tests;
