//! RSA Key Generator's pure parts, `main`'s `src/utils/rsa-key-generator.ts`
//! and the key size check in `RsaKeyGenerator.tsx`: the sizes it makes, and a
//! key's DER written as PEM. The keys themselves come from the browser
//! (`platform::crypto`), never from here.

use logic_base64_codec::btoa;

/// The key sizes, in bits, as `main`'s `KEY_SIZES` lists them.
pub const KEY_SIZES: [u32; 2] = [2048, 4096];

/// Why a size that is not one of [`KEY_SIZES`] is refused.
pub const KEY_SIZE_ERROR: &str = "Key size must be 2048 or 4096 bits";

/// The label of a public key's PEM block (an SPKI).
pub const PUBLIC_LABEL: &str = "PUBLIC KEY";

/// The label of a private key's PEM block (a PKCS #8).
pub const PRIVATE_LABEL: &str = "PRIVATE KEY";

/// The characters of one line of a PEM body.
const LINE: usize = 64;

/// `size` as the bits to ask the browser for, or why it is none: `main` holds
/// a saved size to the two it offers and shows the reason in the status slot.
/// A size is a number in what is saved, so `2048.5` and `-1` are refused as
/// `1024` is.
pub fn key_bits(size: f64) -> Result<u32, String> {
    KEY_SIZES
        .into_iter()
        .find(|bits| f64::from(*bits).to_bits() == size.to_bits())
        .ok_or_else(|| KEY_SIZE_ERROR.to_owned())
}

/// `arrayBufferToPem`: `der` in Base64, broken into lines of 64 characters
/// between a `-----BEGIN <label>-----` line and an `-----END <label>-----`
/// line, with no newline at the end. No bytes is a block with an empty line.
pub fn pem(der: &[u8], label: &str) -> String {
    let body: Vec<char> = btoa(der).chars().collect();
    let lines: Vec<String> = body
        .chunks(LINE)
        .map(|line| line.iter().collect())
        .collect();
    format!(
        "-----BEGIN {label}-----\n{}\n-----END {label}-----",
        lines.join("\n")
    )
}

#[cfg(test)]
mod tests;
