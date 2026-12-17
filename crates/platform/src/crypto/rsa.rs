//! An RSA key pair from `WebCrypto`, as `main`'s `src/utils/rsa-key-generator.ts`
//! asks for it: RSA-OAEP over SHA-256, public exponent 65537, made by
//! `crypto.subtle.generateKey` (the browser's CSPRNG) and exported as DER. The
//! browser's `CryptoKey`s stay in this file (ADR-0035 §8): what leaves is the
//! two encodings, which the caller wraps (PEM) and shows.
//!
//! The call goes through `js_sys::Reflect` and `SubtleCrypto`, which are in
//! the build already: the typed `RsaHashedKeyGenParams` and `CryptoKeyPair`
//! would add `web-sys` features to every page's main module (see
//! `platform::stylesheet`).

use std::fmt;

use crate::Error;

/// A key pair, as the browser exports it.
#[derive(Clone, PartialEq, Eq)]
pub struct RsaKeyPair {
    /// The public key, `SubjectPublicKeyInfo` (the DER of a `PUBLIC KEY`).
    pub public_spki: Vec<u8>,
    /// The private key, PKCS #8 (the DER of a `PRIVATE KEY`).
    pub private_pkcs8: Vec<u8>,
}

/// Names the type and nothing of the key, so logging a pair never shows it.
impl fmt::Debug for RsaKeyPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RsaKeyPair")
    }
}

/// A new key pair of `modulus_bits` bits. The browser refusing, for a size it
/// does not make, is [`Error::Browser`]; a page with no `crypto.subtle`, as one
/// served over plain HTTP has none, and the host are [`Error::Unsupported`].
///
/// The browser starts when this is called, not when the future is first
/// polled, so a refusal is handled even if the future is dropped unpolled.
/// Dropping the future after that only drops the answer: the browser finishes
/// the key and nothing keeps it.
pub fn generate_rsa_oaep_key_pair(
    modulus_bits: u32,
) -> impl Future<Output = Result<RsaKeyPair, Error>> + use<> {
    #[cfg(target_arch = "wasm32")]
    {
        js::generate(modulus_bits)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = modulus_bits;
        std::future::ready(Err(Error::Unsupported))
    }
}

#[cfg(target_arch = "wasm32")]
mod js {
    use std::future::Future;

    use js_sys::{Array, Object, Reflect, Uint8Array};
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{CryptoKey, SubtleCrypto};

    use super::RsaKeyPair;
    use crate::Error;
    use crate::crypto::js::{Settled, subtle};
    use crate::promise::settle;

    /// 65537, big-endian: the exponent every browser's keys use.
    const PUBLIC_EXPONENT: [u8; 3] = [0x01, 0x00, 0x01];

    /// `{ name, hash, modulusLength, publicExponent }`.
    fn algorithm(modulus_bits: u32) -> Result<Object, Error> {
        let object = Object::new();
        let fields = [
            ("name", JsValue::from_str("RSA-OAEP")),
            ("hash", JsValue::from_str("SHA-256")),
            ("modulusLength", JsValue::from(modulus_bits)),
            (
                "publicExponent",
                Uint8Array::from(PUBLIC_EXPONENT.as_slice()).into(),
            ),
        ];
        for (name, value) in fields {
            Reflect::set(&object, &JsValue::from_str(name), &value)
                .map_err(Error::thrown("Reflect.set"))?;
        }
        Ok(object)
    }

    /// One half of the pair `generateKey` settled with.
    fn half(pair: &JsValue, name: &str) -> Result<CryptoKey, Error> {
        Reflect::get(pair, &JsValue::from_str(name))
            .map_err(Error::thrown("CryptoKeyPair"))?
            .dyn_into()
            .map_err(|_| Error::Browser {
                call: "SubtleCrypto.generateKey",
                message: format!("it settled with no {name}"),
            })
    }

    /// Starts exporting `key` in `format`.
    fn export(
        subtle: &SubtleCrypto,
        format: &str,
        key: &CryptoKey,
    ) -> Result<impl Future<Output = Settled> + use<>, Error> {
        let promise = subtle
            .export_key(format, key)
            .map_err(Error::thrown("SubtleCrypto.exportKey"))?;
        Ok(settle(&promise))
    }

    fn bytes(settled: Settled) -> Result<Vec<u8>, Error> {
        let buffer = settled.map_err(Error::thrown("SubtleCrypto.exportKey"))?;
        Ok(Uint8Array::new(&buffer).to_vec())
    }

    pub(super) fn generate(
        modulus_bits: u32,
    ) -> impl Future<Output = Result<RsaKeyPair, Error>> + use<> {
        let started = subtle().and_then(|subtle| {
            let usages: Array = ["encrypt", "decrypt"]
                .into_iter()
                .map(JsValue::from_str)
                .collect();
            let promise = subtle
                .generate_key_with_object(&algorithm(modulus_bits)?, true, &usages)
                .map_err(Error::thrown("SubtleCrypto.generateKey"))?;
            Ok((subtle, settle(&promise)))
        });
        async move {
            let (subtle, generating) = started?;
            let pair = generating
                .await
                .map_err(Error::thrown("SubtleCrypto.generateKey"))?;
            let public = export(&subtle, "spki", &half(&pair, "publicKey")?)?;
            let private = export(&subtle, "pkcs8", &half(&pair, "privateKey")?)?;
            Ok(RsaKeyPair {
                public_spki: bytes(public.await)?,
                private_pkcs8: bytes(private.await)?,
            })
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;

    #[test]
    fn generating_is_unsupported_on_the_host() {
        let future = generate_rsa_oaep_key_pair(2048);
        let Poll::Ready(made) = pin!(future).poll(&mut Context::from_waker(Waker::noop())) else {
            unreachable!("the host settles at once")
        };
        assert_eq!(made, Err(Error::Unsupported));
    }

    #[test]
    fn a_key_pair_shows_nothing_of_itself() {
        let pair = RsaKeyPair {
            public_spki: vec![1, 2, 3],
            private_pkcs8: vec![4, 5, 6],
        };
        assert_eq!(format!("{pair:?}"), "RsaKeyPair");
    }
}
