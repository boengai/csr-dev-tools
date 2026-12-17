//! AES Encrypt/Decrypt's conversions, `main`'s `src/utils/aes.ts`
//! (`aesEncrypt`, `aesDecrypt`): what is encrypted is the UTF-8 of the text,
//! under an AES-GCM key that PBKDF2 over SHA-256 derives from the password and
//! a salt, and the blob is Base64 (`btoa`) over:
//!
//! - **v2**, what is written: `0x01` ‖ salt (16 bytes) ‖ IV (12 bytes) ‖
//!   ciphertext and tag, with 600,000 rounds of PBKDF2;
//! - **v1**, the legacy layout that is still read: salt ‖ IV ‖ ciphertext and
//!   tag, with 100,000 rounds, and no version byte.
//!
//! A blob that starts with `0x01` is read as v2 first, and as v1 if that fails:
//! a v1 salt may begin with that byte. A blob that neither layout opens, a
//! wrong password, a truncated blob and a changed byte included, is [`Failed`]:
//! AES-GCM's tag is checked before any byte comes out, and no garbage is ever
//! given as the text.
//!
//! The primitives are the browser's (`crypto.subtle`, ADR-0033), so they are a
//! [`Crypto`] this crate is given, and the layout, the version dispatch and the
//! Base64 are what it holds, and what its tests check.

use std::future::Future;

use logic_base64_codec::{atob, btoa, text_of};

/// The salt's length in bytes.
pub const SALT_LENGTH: usize = 16;
/// The IV's length in bytes.
pub const IV_LENGTH: usize = 12;
/// The authentication tag AES-GCM puts after the ciphertext, in bytes.
pub const TAG_LENGTH: usize = 16;
/// The first byte of a v2 blob.
pub const VERSION_V2: u8 = 0x01;
/// PBKDF2's rounds for the legacy v1 layout.
pub const ITERATIONS_V1: u32 = 100_000;
/// PBKDF2's rounds for v2, which is what is written.
pub const ITERATIONS_V2: u32 = 600_000;

/// What `crypto.subtle` and `crypto.getRandomValues` do, which a browser
/// supplies. Each can fail, and why does not matter: nothing is given for a
/// failure.
pub trait Crypto {
    /// A key from [`derive`](Self::derive), for [`encrypt`](Self::encrypt) and
    /// [`decrypt`](Self::decrypt).
    type Key;

    /// Fills `bytes` with cryptographically strong random bytes.
    fn random(&self, bytes: &mut [u8]) -> Result<(), Failed>;

    /// The AES-GCM key (256 bits) that PBKDF2 over SHA-256 derives from
    /// `password` and `salt`, in `iterations` rounds.
    fn derive(
        &self,
        password: &[u8],
        salt: &[u8],
        iterations: u32,
    ) -> impl Future<Output = Result<Self::Key, Failed>>;

    /// AES-GCM: `plaintext` under `iv`, as the ciphertext and then its tag.
    fn encrypt(
        &self,
        key: &Self::Key,
        iv: &[u8],
        plaintext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>>;

    /// AES-GCM: the plaintext of `ciphertext` (with its tag) under `iv`, or a
    /// failure when the tag does not match.
    fn decrypt(
        &self,
        key: &Self::Key,
        iv: &[u8],
        ciphertext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>>;
}

/// An encryption or a decryption that gave nothing: `main`'s thrown error,
/// which the Tool words for the mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;

/// `aesEncrypt`: `plaintext` under `password`, as a v2 blob in Base64. A salt
/// and an IV are drawn at random, so the same text gives a different blob each
/// time.
pub async fn encrypt<C: Crypto>(
    crypto: &C,
    plaintext: &str,
    password: &str,
) -> Result<String, Failed> {
    let mut salt = [0_u8; SALT_LENGTH];
    let mut iv = [0_u8; IV_LENGTH];
    crypto.random(&mut salt)?;
    crypto.random(&mut iv)?;
    let key = crypto
        .derive(password.as_bytes(), &salt, ITERATIONS_V2)
        .await?;
    let ciphertext = crypto.encrypt(&key, &iv, plaintext.as_bytes()).await?;
    Ok(btoa(&blob_v2(&salt, &iv, &ciphertext)))
}

/// A v2 blob: the version, the salt, the IV, then the ciphertext.
fn blob_v2(salt: &[u8], iv: &[u8], ciphertext: &[u8]) -> Vec<u8> {
    let mut blob = Vec::with_capacity(1 + salt.len() + iv.len() + ciphertext.len());
    blob.push(VERSION_V2);
    blob.extend_from_slice(salt);
    blob.extend_from_slice(iv);
    blob.extend_from_slice(ciphertext);
    blob
}

/// `aesDecrypt`: the text a Base64 blob holds under `password`. A blob that
/// begins with the v2 version byte is read as v2, and as v1 if that fails.
pub async fn decrypt<C: Crypto>(
    crypto: &C,
    encrypted: &str,
    password: &str,
) -> Result<String, Failed> {
    let data = atob(encrypted).map_err(|_| Failed)?;
    if data.first() == Some(&VERSION_V2)
        && let Ok(text) = decrypt_layout(crypto, &data, password, 1, ITERATIONS_V2).await
    {
        return Ok(text);
    }
    decrypt_layout(crypto, &data, password, 0, ITERATIONS_V1).await
}

/// The text of the blob in `data` whose salt starts at `offset`, derived in
/// `iterations` rounds.
///
/// A blob too short to hold a salt, an IV and the tag is refused before the key
/// is derived: the browser would refuse its ciphertext (under 16 bytes) after
/// the work, and no blob that short was ever written.
async fn decrypt_layout<C: Crypto>(
    crypto: &C,
    data: &[u8],
    password: &str,
    offset: usize,
    iterations: u32,
) -> Result<String, Failed> {
    let payload = data.get(offset..).ok_or(Failed)?;
    if payload.len() < SALT_LENGTH + IV_LENGTH + TAG_LENGTH {
        return Err(Failed);
    }
    let (salt, rest) = payload.split_at(SALT_LENGTH);
    let (iv, ciphertext) = rest.split_at(IV_LENGTH);
    let key = crypto.derive(password.as_bytes(), salt, iterations).await?;
    let plaintext = crypto.decrypt(&key, iv, ciphertext).await?;
    Ok(text_of(&plaintext))
}

#[cfg(test)]
mod tests;
