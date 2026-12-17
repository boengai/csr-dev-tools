//! What `main`'s `src/utils/ssh-fingerprint.ts` (`analyzeSshKey`) reads of an
//! SSH public key: the line of an `authorized_keys` file, with or without
//! options before the key, read as far as its type, its size and its comment,
//! and fingerprinted as `ssh-keygen -l` does.
//!
//! The text is untrusted. It is bounded first, nothing in it is ever run or
//! drawn as markup, and a blob that is cut short, that claims more than it
//! holds, or that names another type than its line, is [`Failure::Unrecognised`].

mod blob;
mod line;

use std::fmt;

use logic_base64_codec::{atob, btoa};
use logic_hash::md5_digest;
use logic_shared::bytes_to_hex;
use logic_shared::sha256;

/// `main`'s `MAX_INPUT_LENGTH`, in the UTF-16 code units JavaScript's `length` counts.
const MAX_INPUT_LENGTH: usize = 16_384;

/// What `main`'s `analyzeSshKey` returns of a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshKeyInfo {
    pub bits: usize,
    pub comment: String,
    pub key_type: &'static str,
    /// Colon-separated lowercase hex, 16 bytes.
    pub md5: String,
    /// `SHA256:` and the digest in Base64, without padding.
    pub sha256: String,
}

/// Why a source is not read as a key; its `Display` is the words `main` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    TooLarge,
    PrivateKey,
    Unrecognised,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "Input too large. SSH public keys are typically under 1 KB.",
            Self::PrivateKey => {
                "This appears to be a private key. Only paste public keys for security."
            }
            Self::Unrecognised => "SSH key format not recognized (e.g., ssh-rsa AAAA... user@host)",
        })
    }
}

/// The key `source` holds, or why it holds none. `source` is trimmed as
/// JavaScript trims it, then checked for size, then for a private key.
pub fn analyze(source: &str) -> Result<SshKeyInfo, Failure> {
    let input = line::trim(source);
    // Counts one past the limit and no further, so a paste of any size is answered at once.
    if input.encode_utf16().take(MAX_INPUT_LENGTH + 1).count() > MAX_INPUT_LENGTH {
        return Err(Failure::TooLarge);
    }
    if line::has_private_key(input) {
        return Err(Failure::PrivateKey);
    }
    let parsed = line::parse(input).ok_or(Failure::Unrecognised)?;
    let bytes = atob(parsed.blob).map_err(|_| Failure::Unrecognised)?;
    let bits = blob::bits(&bytes, parsed.key_type).ok_or(Failure::Unrecognised)?;
    let digest = md5_digest(&bytes);
    let colons: Vec<String> = digest.iter().map(|b| bytes_to_hex(&[*b])).collect();
    let sha = btoa(&sha256::compute(&bytes));
    Ok(SshKeyInfo {
        bits,
        comment: parsed.comment,
        key_type: parsed.key_type,
        md5: colons.join(":"),
        sha256: format!("SHA256:{}", sha.trim_end_matches('=')),
    })
}

#[cfg(test)]
mod tests;
