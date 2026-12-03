//! Keys from a password and AES-GCM, through `WebCrypto` (`crypto.subtle`), as
//! `main`'s `src/utils/aes.ts` calls it: PBKDF2 over SHA-256 turns a password
//! and a salt into a 256-bit AES-GCM key, which encrypts and decrypts with an
//! IV the caller picks. The key is opaque (ADR-0035 §8): a Tool never names the
//! browser's `CryptoKey`, and nothing can read the key's bytes back, since the
//! browser keeps it non-extractable.
//!
//! The salt and the IV are the caller's to choose, [`random::fill`] gives them
//! (the browser must never be handed the same IV twice under one key).
//!
//! [`random::fill`]: crate::random::fill

use std::fmt;

use crate::Error;

mod rsa;

pub use self::rsa::{RsaKeyPair, generate_rsa_oaep_key_pair};

/// A key derived from a password: AES-GCM, 256 bits, for encrypting and
/// decrypting only. Cloning it clones the handle to the browser's key.
#[derive(Clone)]
pub struct AesGcmKey {
    #[cfg(target_arch = "wasm32")]
    key: web_sys::CryptoKey,
}

/// Names the type and nothing of the key, so logging one never shows it.
impl fmt::Debug for AesGcmKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AesGcmKey")
    }
}

impl AesGcmKey {
    /// The key PBKDF2 (SHA-256, `iterations` rounds) derives from `password`
    /// and `salt`. The browser refusing, for example for no rounds, is
    /// [`Error::Browser`]; a page with no `crypto.subtle`, as one served over
    /// plain HTTP has none, and the host are [`Error::Unsupported`].
    ///
    /// The browser starts when this is called, not when the future is first
    /// polled, so a refusal is handled even if the future is dropped unpolled.
    pub fn derive(
        password: &[u8],
        salt: &[u8],
        iterations: u32,
    ) -> impl Future<Output = Result<Self, Error>> + use<> {
        #[cfg(target_arch = "wasm32")]
        {
            let started = js::import_password(password);
            let salt = js_sys::Uint8Array::from(salt);
            async move {
                let (subtle, importing) = started?;
                let base = js::key(importing.await, "SubtleCrypto.importKey")?;
                let deriving = js::derive_key(&subtle, &base, &salt, iterations)?;
                let key = js::key(deriving.await, "SubtleCrypto.deriveKey")?;
                Ok(Self { key })
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (password, salt, iterations);
            std::future::ready(Err(Error::Unsupported))
        }
    }

    /// `plaintext` encrypted under `iv`: the ciphertext, followed by its
    /// 16-byte authentication tag.
    pub fn encrypt(
        &self,
        iv: &[u8],
        plaintext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Error>> + use<> {
        #[cfg(target_arch = "wasm32")]
        {
            js::transform(&self.key, iv, plaintext, js::Direction::Encrypt)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (iv, plaintext);
            std::future::ready(Err(Error::Unsupported))
        }
    }

    /// `ciphertext` (with its tag) decrypted under `iv`. A wrong key, a wrong
    /// IV and a ciphertext that was changed all fail the tag, and are
    /// [`Error::Browser`] (an `OperationError`): no bytes come out of any of
    /// them.
    pub fn decrypt(
        &self,
        iv: &[u8],
        ciphertext: &[u8],
    ) -> impl Future<Output = Result<Vec<u8>, Error>> + use<> {
        #[cfg(target_arch = "wasm32")]
        {
            js::transform(&self.key, iv, ciphertext, js::Direction::Decrypt)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (iv, ciphertext);
            std::future::ready(Err(Error::Unsupported))
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod js {
    use std::future::Future;

    use js_sys::{Array, Uint8Array};
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{AesDerivedKeyParams, AesGcmParams, CryptoKey, Pbkdf2Params, SubtleCrypto};

    use crate::Error;
    use crate::promise::settle;

    pub(super) type Settled = Result<JsValue, JsValue>;

    /// `crypto.subtle`, which only a secure page has. web-sys types it as
    /// always there, so calling through a missing one would throw.
    pub(super) fn subtle() -> Result<SubtleCrypto, Error> {
        let crypto = crate::globals::crypto()?;
        js_sys::Reflect::get(&crypto, &"subtle".into())
            .ok()
            .and_then(|subtle| subtle.dyn_into().ok())
            .ok_or(Error::Unsupported)
    }

    fn usages(names: [&str; 2]) -> Array {
        names.into_iter().map(JsValue::from_str).collect()
    }

    /// Starts importing `password` as PBKDF2 key material, and the promise's
    /// settling with it.
    pub(super) fn import_password(
        password: &[u8],
    ) -> Result<(SubtleCrypto, impl Future<Output = Settled> + use<>), Error> {
        let subtle = subtle()?;
        let bytes = Uint8Array::from(password);
        let usages: Array = ["deriveKey"].into_iter().map(JsValue::from_str).collect();
        let promise = subtle
            .import_key_with_str("raw", &bytes, "PBKDF2", false, &usages)
            .map_err(Error::thrown("SubtleCrypto.importKey"))?;
        Ok((subtle, settle(&promise)))
    }

    pub(super) fn derive_key(
        subtle: &SubtleCrypto,
        base: &CryptoKey,
        salt: &Uint8Array,
        iterations: u32,
    ) -> Result<impl Future<Output = Settled> + use<>, Error> {
        let algorithm =
            Pbkdf2Params::new("PBKDF2", &JsValue::from_str("SHA-256"), iterations, salt);
        let derived = AesDerivedKeyParams::new("AES-GCM", 256);
        let promise = subtle
            .derive_key_with_object_and_object(
                &algorithm,
                base,
                &derived,
                false,
                &usages(["decrypt", "encrypt"]),
            )
            .map_err(Error::thrown("SubtleCrypto.deriveKey"))?;
        Ok(settle(&promise))
    }

    /// The key a promise settled with, or why it did not.
    pub(super) fn key(settled: Settled, call: &'static str) -> Result<CryptoKey, Error> {
        settled
            .map_err(Error::thrown(call))?
            .dyn_into()
            .map_err(|_| Error::Browser {
                call,
                message: "it settled with something that is not a key".to_owned(),
            })
    }

    #[derive(Clone, Copy)]
    pub(super) enum Direction {
        Encrypt,
        Decrypt,
    }

    /// Encrypts or decrypts `data`. Started now, for the same reason
    /// [`AesGcmKey::derive`](super::AesGcmKey::derive) is.
    pub(super) fn transform(
        key: &CryptoKey,
        iv: &[u8],
        data: &[u8],
        direction: Direction,
    ) -> impl Future<Output = Result<Vec<u8>, Error>> + use<> {
        let call = match direction {
            Direction::Encrypt => "SubtleCrypto.encrypt",
            Direction::Decrypt => "SubtleCrypto.decrypt",
        };
        let started = subtle().and_then(|subtle| {
            let params = AesGcmParams::new("AES-GCM", &Uint8Array::from(iv));
            let promise = match direction {
                Direction::Encrypt => subtle.encrypt_with_object_and_u8_array(&params, key, data),
                Direction::Decrypt => subtle.decrypt_with_object_and_u8_array(&params, key, data),
            };
            Ok(settle(&promise.map_err(Error::thrown(call))?))
        });
        async move {
            let buffer = started?.await.map_err(Error::thrown(call))?;
            Ok(Uint8Array::new(&buffer).to_vec())
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    /// What the future is ready with, or panics if it waits.
    fn ready<T>(future: impl Future<Output = T>) -> T {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => value,
            Poll::Pending => unreachable!("the host settles at once"),
        }
    }

    #[test]
    fn deriving_is_unsupported_on_the_host() {
        let derived = ready(AesGcmKey::derive(b"password", &[0; 16], 600_000));
        assert_eq!(derived.err(), Some(Error::Unsupported));
    }

    #[test]
    fn encrypting_and_decrypting_are_unsupported_on_the_host() {
        let key = AesGcmKey {};
        assert_eq!(
            ready(key.encrypt(&[0; 12], b"text")),
            Err(Error::Unsupported)
        );
        assert_eq!(
            ready(key.decrypt(&[0; 12], &[0; 20])),
            Err(Error::Unsupported)
        );
    }

    #[test]
    fn a_key_shows_nothing_of_itself() {
        assert_eq!(format!("{:?}", AesGcmKey {}), "AesGcmKey");
    }
}
