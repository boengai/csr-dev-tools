//! The browser as `logic-aes` takes it: `platform`'s key derivation, AES-GCM
//! and random bytes.

use std::future::Future;

use logic_aes::{Crypto, Failed};
use platform::crypto::AesGcmKey;

/// `crypto.subtle` and `crypto.getRandomValues`. Why one refuses is no matter
/// to the person using the Tool, and a wrong password is no fault to log: it
/// is a `Failed` and no more.
pub(crate) struct Browser;

/// A refusal, with nothing of what was asked.
fn failed(_: &platform::Error) -> Failed {
    Failed
}

impl Crypto for Browser {
    type Key = AesGcmKey;

    fn random(&self, bytes: &mut [u8]) -> Result<(), Failed> {
        platform::random::fill(bytes).map_err(|error| failed(&error))
    }

    fn derive(
        &self,
        password: &[u8],
        salt: &[u8],
        iterations: u32,
    ) -> impl Future<Output = Result<AesGcmKey, Failed>> {
        let derived = AesGcmKey::derive(password, salt, iterations);
        async move { derived.await.map_err(|error| failed(&error)) }
    }

    fn encrypt(
        &self,
        key: &AesGcmKey,
        iv: &[u8],
        plaintext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>> {
        let encrypted = key.encrypt(iv, plaintext);
        async move { encrypted.await.map_err(|error| failed(&error)) }
    }

    fn decrypt(
        &self,
        key: &AesGcmKey,
        iv: &[u8],
        ciphertext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Failed>> {
        let decrypted = key.decrypt(iv, ciphertext);
        async move { decrypted.await.map_err(|error| failed(&error)) }
    }
}
