//! HMAC (RFC 2104) over `logic-shared`'s SHA-2 digests, as hex or base64.

/// SHA-256 block size in bytes.
const SHA256_BLOCK_SIZE: usize = 64;

/// SHA-384 and SHA-512 block size in bytes.
const SHA512_BLOCK_SIZE: usize = 128;

/// Compute HMAC per RFC 2104.
///
/// - `key`: secret key bytes
/// - `message`: message bytes
/// - `hash_fn`: hash function that takes a byte slice and returns a `Vec<u8>`
/// - `block_size`: the hash function's internal block size in bytes
fn hmac(
    key: &[u8],
    message: &[u8],
    hash_fn: impl Fn(&[u8]) -> Vec<u8>,
    block_size: usize,
) -> Vec<u8> {
    // If key is longer than block size, hash it first.
    let mut key_block = if key.len() > block_size {
        hash_fn(key)
    } else {
        key.to_vec()
    };

    // Pad key to block_size with zeros.
    key_block.resize(block_size, 0x00);

    // Compute inner and outer padded keys.
    let ipad: Vec<u8> = key_block.iter().map(|&b| b ^ 0x36).collect();
    let opad: Vec<u8> = key_block.iter().map(|&b| b ^ 0x5c).collect();

    // Inner hash: H(ipad || message)
    let mut inner_input = ipad;
    inner_input.extend_from_slice(message);
    let inner_hash = hash_fn(&inner_input);

    // Outer hash: H(opad || inner_hash)
    let mut outer_input = opad;
    outer_input.extend_from_slice(&inner_hash);
    hash_fn(&outer_input)
}

/// SHA-256 wrapper returning Vec<u8>.
fn sha256_vec(data: &[u8]) -> Vec<u8> {
    logic_shared::sha256::compute(data).to_vec()
}

/// SHA-384 wrapper returning Vec<u8>.
fn sha384_vec(data: &[u8]) -> Vec<u8> {
    logic_shared::sha384::compute(data).to_vec()
}

/// SHA-512 wrapper returning Vec<u8>.
fn sha512_vec(data: &[u8]) -> Vec<u8> {
    logic_shared::sha512::compute(data).to_vec()
}

/// Encode bytes as standard base64 with padding.
pub fn bytes_to_base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let (chunks, remainder) = bytes.as_chunks::<3>();

    for chunk in chunks {
        let b0 = chunk[0] as usize;
        let b1 = chunk[1] as usize;
        let b2 = chunk[2] as usize;
        output.push(ALPHABET[b0 >> 2] as char);
        // The two halves share no bits, so `+` joins them. With `|`, a mutant
        // that swaps in `^` would behave the same, and no test could catch it.
        output.push(ALPHABET[((b0 & 0x03) << 4) + (b1 >> 4)] as char);
        output.push(ALPHABET[((b1 & 0x0f) << 2) + (b2 >> 6)] as char);
        output.push(ALPHABET[b2 & 0x3f] as char);
    }

    match remainder.len() {
        1 => {
            let b0 = remainder[0] as usize;
            output.push(ALPHABET[b0 >> 2] as char);
            output.push(ALPHABET[(b0 & 0x03) << 4] as char);
            output.push('=');
            output.push('=');
        }
        2 => {
            let b0 = remainder[0] as usize;
            let b1 = remainder[1] as usize;
            output.push(ALPHABET[b0 >> 2] as char);
            output.push(ALPHABET[((b0 & 0x03) << 4) + (b1 >> 4)] as char);
            output.push(ALPHABET[(b1 & 0x0f) << 2] as char);
            output.push('=');
        }
        _ => {}
    }

    output
}

/// Compute HMAC-SHA256 of `message` with `key`, returned as lowercase hex.
pub fn hmac_sha256(key: &str, message: &str) -> String {
    let digest = hmac(
        key.as_bytes(),
        message.as_bytes(),
        sha256_vec,
        SHA256_BLOCK_SIZE,
    );
    logic_shared::bytes_to_hex(&digest)
}

/// Compute HMAC-SHA384 of `message` with `key`, returned as lowercase hex.
pub fn hmac_sha384(key: &str, message: &str) -> String {
    let digest = hmac(
        key.as_bytes(),
        message.as_bytes(),
        sha384_vec,
        SHA512_BLOCK_SIZE,
    );
    logic_shared::bytes_to_hex(&digest)
}

/// Compute HMAC-SHA512 of `message` with `key`, returned as lowercase hex.
pub fn hmac_sha512(key: &str, message: &str) -> String {
    let digest = hmac(
        key.as_bytes(),
        message.as_bytes(),
        sha512_vec,
        SHA512_BLOCK_SIZE,
    );
    logic_shared::bytes_to_hex(&digest)
}

/// Compute HMAC-SHA256 of `message` with `key`, returned as base64.
pub fn hmac_sha256_base64(key: &str, message: &str) -> String {
    let digest = hmac(
        key.as_bytes(),
        message.as_bytes(),
        sha256_vec,
        SHA256_BLOCK_SIZE,
    );
    bytes_to_base64(&digest)
}

/// Compute HMAC-SHA384 of `message` with `key`, returned as base64.
pub fn hmac_sha384_base64(key: &str, message: &str) -> String {
    let digest = hmac(
        key.as_bytes(),
        message.as_bytes(),
        sha384_vec,
        SHA512_BLOCK_SIZE,
    );
    bytes_to_base64(&digest)
}

/// Compute HMAC-SHA512 of `message` with `key`, returned as base64.
pub fn hmac_sha512_base64(key: &str, message: &str) -> String {
    let digest = hmac(
        key.as_bytes(),
        message.as_bytes(),
        sha512_vec,
        SHA512_BLOCK_SIZE,
    );
    bytes_to_base64(&digest)
}

/// The names the HMAC Generator offers its hash, in the order of its buttons.
pub const ALGORITHM_NAMES: [&str; 3] = ["SHA-256", "SHA-384", "SHA-512"];

/// The hash it starts on.
pub const DEFAULT_ALGORITHM: &str = "SHA-256";

/// The names the HMAC Generator offers its encoding, in the order of its
/// buttons.
pub const ENCODING_NAMES: [&str; 2] = ["hex", "base64"];

/// The encoding it starts on.
pub const DEFAULT_ENCODING: &str = "hex";

/// A hash the HMAC Generator offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    Sha256,
    Sha384,
    Sha512,
}

impl Algorithm {
    /// The algorithm of one of [`ALGORITHM_NAMES`].
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "SHA-256" => Some(Self::Sha256),
            "SHA-384" => Some(Self::Sha384),
            "SHA-512" => Some(Self::Sha512),
            _ => None,
        }
    }
}

/// How the HMAC Generator writes the digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Hex,
    Base64,
}

impl Encoding {
    /// The encoding of one of [`ENCODING_NAMES`].
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "hex" => Some(Self::Hex),
            "base64" => Some(Self::Base64),
            _ => None,
        }
    }
}

/// The HMAC of the UTF-8 bytes of `message` under the UTF-8 bytes of `key`,
/// `main`'s `generateHmac`: lowercase hex, or base64 with padding.
pub fn generate(message: &str, key: &str, algorithm: Algorithm, encoding: Encoding) -> String {
    match (algorithm, encoding) {
        (Algorithm::Sha256, Encoding::Hex) => hmac_sha256(key, message),
        (Algorithm::Sha384, Encoding::Hex) => hmac_sha384(key, message),
        (Algorithm::Sha512, Encoding::Hex) => hmac_sha512(key, message),
        (Algorithm::Sha256, Encoding::Base64) => hmac_sha256_base64(key, message),
        (Algorithm::Sha384, Encoding::Base64) => hmac_sha384_base64(key, message),
        (Algorithm::Sha512, Encoding::Base64) => hmac_sha512_base64(key, message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Critical test vectors ---

    #[test]
    fn hmac_sha256_secret_hello() {
        assert_eq!(
            hmac_sha256("secret", "hello"),
            "88aab3ede8d3adf94d26ab90d3bafd4a2083070c3bcce9c014ee04a443847c0b"
        );
    }

    #[test]
    fn hmac_sha256_base64_secret_hello() {
        assert_eq!(
            hmac_sha256_base64("secret", "hello"),
            "iKqz7ejTrflNJquQ07r9SiCDBww7zOnAFO4EpEOEfAs="
        );
    }

    #[test]
    fn hmac_sha384_secret_hello() {
        assert_eq!(
            hmac_sha384("secret", "hello"),
            "7e1e620ca0068fd1fce00c1ad3f5c6dbb12874dd2fb9c26502d09d0d804f2c0ba1d921b9458416cba480417571001e18"
        );
        assert_eq!(
            hmac_sha384_base64("secret", "hello"),
            "fh5iDKAGj9H84Awa0/XG27EodN0vucJlAtCdDYBPLAuh2SG5RYQWy6SAQXVxAB4Y"
        );
    }

    #[test]
    fn hmac_sha512_secret_hello() {
        assert_eq!(
            hmac_sha512("secret", "hello"),
            "db1595ae88a62fd151ec1cba81b98c39df82daae7b4cb9820f446d5bf02f1dcfca6683d88cab3e273f5963ab8ec469a746b5b19086371239f67d1e5f99a79440"
        );
        assert_eq!(
            hmac_sha512_base64("secret", "hello"),
            "2xWVroimL9FR7By6gbmMOd+C2q57TLmCD0RtW/AvHc/KZoPYjKs+Jz9ZY6uOxGmnRrWxkIY3Ejn2fR5fmaeUQA=="
        );
    }

    #[test]
    fn rfc4231_case_2() {
        assert_eq!(
            hmac_sha256("Jefe", "what do ya want for nothing?"),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert_eq!(
            hmac_sha384("Jefe", "what do ya want for nothing?"),
            "af45d2e376484031617f78d2b58a6b1b9c7ef464f5a01b47e42ec3736322445e8e2240ca5e69e2c78b3239ecfab21649"
        );
        assert_eq!(
            hmac_sha512("Jefe", "what do ya want for nothing?"),
            "164b7a7bfcf819e2e395fbe73b56e0a387bd64222e831fd610270cd7ea2505549758bf75c05a994a6d034f65f8f0e6fdcaeab1a34d4a6b4b636e070a38bce737"
        );
    }

    #[test]
    fn empty_message() {
        assert_eq!(
            hmac_sha256("secret", ""),
            "f9e66e179b6747ae54108f82f8ade8b3c25d76fd30afde6c395822c530196169"
        );
        assert_eq!(
            hmac_sha384("secret", ""),
            "b818f4664d0826b102b72cf2a687f558368f2152b15b83a7f389e48c335fc455282c61e97335dae370bac31a8196772d"
        );
        assert_eq!(
            hmac_sha512("secret", ""),
            "b0e9650c5faf9cd8ae02276671545424104589b3656731ec193b25d01b07561c27637c2d4d68389d6cf5007a8632c26ec89ba80a01c77a6cdd389ec28db43901"
        );
    }

    #[test]
    fn different_keys_produce_different_results() {
        let r1 = hmac_sha256("key1", "hello");
        let r2 = hmac_sha256("key2", "hello");
        assert_ne!(r1, r2);
    }

    // A key longer than the block is hashed first; one that fills it is not.
    // SHA-256 has 64-byte blocks, SHA-384 and SHA-512 have 128.
    #[test]
    fn sha256_keys_around_the_block_size() {
        assert_eq!(
            hmac_sha256(&"a".repeat(64), "hello"),
            "ea7912d1e9662c483f7bc3f1a274aad649d88948c240e2c5cc1e4b14c8e67857"
        );
        assert_eq!(
            hmac_sha256(&"a".repeat(65), "hello"),
            "b8269c2a94fe82ded59fe4f7ee5faa72bbb4088e65b7e097e9d020051c8d94fa"
        );
    }

    #[test]
    fn sha384_keys_around_the_block_size() {
        assert_eq!(
            hmac_sha384(&"a".repeat(65), "hello"),
            "3aac64c38a98a37f1d91ae422350fea9004833657eb0e3f78235ddc83433b0ec3c2362d6f3e8860f2229377d55c56dc5"
        );
        assert_eq!(
            hmac_sha384(&"a".repeat(128), "hello"),
            "7e4f69fe3fd2d94b21e2a5fd82a7e9c7e044d07c36f54877964e12579dc90d8c06ac4be64d4490cc497f5da57921fa16"
        );
        assert_eq!(
            hmac_sha384(&"a".repeat(129), "hello"),
            "6c69f86192c206000d8e587f42f037bba529a0e71db5d934218b5e6a57aa860c68fef616754517b9dd82794b802db341"
        );
    }

    #[test]
    fn sha512_keys_around_the_block_size() {
        assert_eq!(
            hmac_sha512(&"a".repeat(65), "hello"),
            "23641ae89f5c77d6ce636d950115ee86b961758af3b8f26f7c2274f2825f3d5c57237c3109152eb171b7c107ae987b8a67382f7eb1531c69fdaeb3fb53fbdfcc"
        );
        assert_eq!(
            hmac_sha512(&"a".repeat(128), "hello"),
            "5697a2835f289d3931fd997d251620e12bfb4ea68bdc415a06d8027132504e8786175c6b0a9917fec3cf3748c77a0f188807d1073c4226fbbc9f7f79336c5ff5"
        );
        assert_eq!(
            hmac_sha512(&"a".repeat(129), "hello"),
            "5a5f68ca37c6e7d650d32109c3c74d91ceabec7fcad52a77d99bac2f1c4193818d719848a3893eee3d0206c4116724b8c1a62e37e3a4c6e95afc8d4864c68d9f"
        );
    }

    // --- Base64 helper ---

    #[test]
    fn base64_hello() {
        assert_eq!(bytes_to_base64(b"hello"), "aGVsbG8=");
    }

    #[test]
    fn base64_empty() {
        assert_eq!(bytes_to_base64(b""), "");
    }

    #[test]
    fn base64_one_byte() {
        assert_eq!(bytes_to_base64(b"M"), "TQ==");
    }

    #[test]
    fn base64_two_bytes() {
        assert_eq!(bytes_to_base64(b"Ma"), "TWE=");
    }

    #[test]
    fn base64_three_bytes() {
        assert_eq!(bytes_to_base64(b"Man"), "TWFu");
    }

    // Bytes that reach `+` and `/`, the end of the alphabet, and a padded group
    // after a full one.
    #[test]
    fn base64_high_bits() {
        assert_eq!(bytes_to_base64(&[0xff]), "/w==");
        assert_eq!(bytes_to_base64(&[0xff, 0xff]), "//8=");
        assert_eq!(bytes_to_base64(&[0xfb, 0xff, 0xbf]), "+/+/");
        assert_eq!(bytes_to_base64(&[0, 0, 0, 0xff]), "AAAA/w==");
    }

    // --- The Tool's choices (`src/utils/hmac.spec.ts`) ---

    #[test]
    fn it_offers_three_hashes_and_two_encodings_starting_on_sha_256_and_hex() {
        assert_eq!(ALGORITHM_NAMES, ["SHA-256", "SHA-384", "SHA-512"]);
        assert_eq!(DEFAULT_ALGORITHM, "SHA-256");
        assert_eq!(ENCODING_NAMES, ["hex", "base64"]);
        assert_eq!(DEFAULT_ENCODING, "hex");
    }

    #[test]
    fn every_name_it_offers_is_one_it_knows_and_no_other_is() {
        let algorithms = [Algorithm::Sha256, Algorithm::Sha384, Algorithm::Sha512];
        for (name, algorithm) in ALGORITHM_NAMES.into_iter().zip(algorithms) {
            assert_eq!(Algorithm::from_name(name), Some(algorithm));
        }
        for (name, encoding) in ENCODING_NAMES
            .into_iter()
            .zip([Encoding::Hex, Encoding::Base64])
        {
            assert_eq!(Encoding::from_name(name), Some(encoding));
        }
        assert_eq!(Algorithm::from_name("SHA-1"), None);
        assert_eq!(Algorithm::from_name("sha-256"), None);
        assert_eq!(Encoding::from_name("HEX"), None);
        assert_eq!(Encoding::from_name(""), None);
    }

    /// `generateHmac('hello', 'secret', 'SHA-256', 'hex')`.
    #[test]
    fn generate_sha_256_hex() {
        assert_eq!(
            generate("hello", "secret", Algorithm::Sha256, Encoding::Hex),
            "88aab3ede8d3adf94d26ab90d3bafd4a2083070c3bcce9c014ee04a443847c0b"
        );
    }

    /// SHA-384 is 48 bytes, 96 hex characters, and SHA-512 is 64 bytes, 128.
    #[test]
    fn generate_sha_384_and_512_hex_have_the_length_of_their_digest() {
        assert_eq!(
            generate("hello", "secret", Algorithm::Sha384, Encoding::Hex).len(),
            96
        );
        assert_eq!(
            generate("hello", "secret", Algorithm::Sha512, Encoding::Hex).len(),
            128
        );
    }

    /// `generateHmac('hello', 'secret', 'SHA-256', 'base64')`.
    #[test]
    fn generate_sha_256_base64() {
        assert_eq!(
            generate("hello", "secret", Algorithm::Sha256, Encoding::Base64),
            "iKqz7ejTrflNJquQ07r9SiCDBww7zOnAFO4EpEOEfAs="
        );
    }

    #[test]
    fn generate_gives_different_results_for_different_keys() {
        let (a, b) = (
            generate("hello", "key1", Algorithm::Sha256, Encoding::Hex),
            generate("hello", "key2", Algorithm::Sha256, Encoding::Hex),
        );
        assert_ne!(a, b);
    }

    #[test]
    fn generate_gives_different_results_for_different_algorithms() {
        let (a, b) = (
            generate("hello", "secret", Algorithm::Sha256, Encoding::Hex),
            generate("hello", "secret", Algorithm::Sha512, Encoding::Hex),
        );
        assert_ne!(a, b);
    }

    /// Each of the six pairs picks its own function, whatever the others do.
    #[test]
    fn generate_picks_the_function_of_each_algorithm_and_encoding() {
        let (m, k) = ("hello", "secret");
        let want = [
            (Algorithm::Sha256, Encoding::Hex, hmac_sha256(k, m)),
            (Algorithm::Sha384, Encoding::Hex, hmac_sha384(k, m)),
            (Algorithm::Sha512, Encoding::Hex, hmac_sha512(k, m)),
            (
                Algorithm::Sha256,
                Encoding::Base64,
                hmac_sha256_base64(k, m),
            ),
            (
                Algorithm::Sha384,
                Encoding::Base64,
                hmac_sha384_base64(k, m),
            ),
            (
                Algorithm::Sha512,
                Encoding::Base64,
                hmac_sha512_base64(k, m),
            ),
        ];
        for (algorithm, encoding, expected) in want {
            assert_eq!(generate(m, k, algorithm, encoding), expected);
        }
    }
}
