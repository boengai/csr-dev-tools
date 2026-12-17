mod md5;
mod sha1;

/// The names the Hash Generator offers, in the order of its buttons.
pub const ALGORITHM_NAMES: [&str; 4] = ["MD5", "SHA-1", "SHA-256", "SHA-512"];

/// The name it starts on.
pub const DEFAULT_ALGORITHM: &str = "SHA-256";

/// A digest the Hash Generator offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algorithm {
    Md5,
    Sha1,
    Sha256,
    Sha512,
}

impl Algorithm {
    /// The algorithm of one of [`ALGORITHM_NAMES`].
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "MD5" => Some(Self::Md5),
            "SHA-1" => Some(Self::Sha1),
            "SHA-256" => Some(Self::Sha256),
            "SHA-512" => Some(Self::Sha512),
            _ => None,
        }
    }
}

/// The digest of the UTF-8 bytes of `text`, as lowercase hex.
pub fn hash(text: &str, algorithm: Algorithm) -> String {
    let bytes = text.as_bytes();
    match algorithm {
        Algorithm::Md5 => md5(text),
        Algorithm::Sha1 => logic_shared::bytes_to_hex(&sha1::compute(bytes)),
        Algorithm::Sha256 => logic_shared::bytes_to_hex(&logic_shared::sha256::compute(bytes)),
        Algorithm::Sha512 => logic_shared::bytes_to_hex(&logic_shared::sha512::compute(bytes)),
    }
}

/// Compute the MD5 hash of a UTF-8 string, returned as lowercase hex.
pub fn md5(input: &str) -> String {
    logic_shared::bytes_to_hex(&md5_digest(input.as_bytes()))
}

/// The 16 bytes of the MD5 digest of `bytes`, which need not be text.
pub fn md5_digest(bytes: &[u8]) -> [u8; 16] {
    md5::compute(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_empty_string() {
        assert_eq!(md5(""), "d41d8cd98f00b204e9800998ecf8427e");
    }

    #[test]
    fn md5_hello() {
        assert_eq!(md5("hello"), "5d41402abc4b2a76b9719d911017c592");
    }

    #[test]
    fn md5_hello_world() {
        assert_eq!(md5("Hello, World!"), "65a8e27d8879283831b664bd8b7f0ad4");
    }

    #[test]
    fn md5_unicode() {
        assert_eq!(md5("Hello, World! 🌍"), "685a17ace9fbc61b3a39a192651af2cf");
    }

    #[test]
    fn md5_large_input() {
        let input = "a".repeat(10000);
        assert_eq!(md5(&input), "0d0c9c4db6953fee9e03f528cafd7d3e");
    }

    #[test]
    fn md5_abc() {
        assert_eq!(md5("abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    /// The digest of bytes that are not UTF-8: a lone 0xff is no text, and the
    /// digest is of that byte, not of its replacement character.
    #[test]
    fn md5_digest_hashes_raw_bytes() {
        assert_eq!(
            logic_shared::bytes_to_hex(&md5_digest(&[0xff])),
            "00594fd4f42ba43fc1ca0427a0576295"
        );
        assert_eq!(
            logic_shared::bytes_to_hex(&md5_digest(b"abc")),
            "900150983cd24fb0d6963f7d28e17f72"
        );
    }

    /// The rest of the RFC 1321 §A.5 test suite.
    #[test]
    fn md5_rfc_1321_suite() {
        let cases = [
            ("a", "0cc175b9c0f1b6a831c399e269772661"),
            ("message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
            (
                "abcdefghijklmnopqrstuvwxyz",
                "c3fcd3d76192e4007dfb496cca67e13b",
            ),
            (
                "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
                "d174ab98d277d9f5a5611c2c9f419d9f",
            ),
            (&"1234567890".repeat(8), "57edf4a22be3c955ac49da2e2107b67a"),
        ];
        for (input, digest) in cases {
            assert_eq!(md5(input), digest, "{input}");
        }
    }

    /// Both sides of each point where the padding takes another block.
    #[test]
    fn md5_padding_boundaries() {
        let cases = [
            (55, "ef1772b6dff9a122358552954ad0df65"),
            (56, "3b0c8ac703f828b04c6c197006d17218"),
            (63, "b06521f39153d618550606be297466d5"),
            (64, "014842d480b571495a4a0363793f7367"),
            (119, "8a7bd0732ed6a28ce75f6dabc90e1613"),
            (120, "5f61c0ccad4cac44c75ff505e1f1e537"),
        ];
        for (len, digest) in cases {
            assert_eq!(md5(&"a".repeat(len)), digest, "{len} bytes");
        }
    }

    /// `src/utils/hash.spec.ts`, case by case.
    #[test]
    fn hash_of_the_empty_string_for_each_algorithm() {
        let cases = [
            (Algorithm::Md5, "d41d8cd98f00b204e9800998ecf8427e"),
            (Algorithm::Sha1, "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
            (
                Algorithm::Sha256,
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                Algorithm::Sha512,
                "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e",
            ),
        ];
        for (algorithm, digest) in cases {
            assert_eq!(hash("", algorithm), digest, "{algorithm:?}");
        }
    }

    #[test]
    fn hash_of_hello() {
        assert_eq!(
            hash("hello", Algorithm::Md5),
            "5d41402abc4b2a76b9719d911017c592"
        );
        assert_eq!(
            hash("hello", Algorithm::Sha256),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert_eq!(
            hash("hello", Algorithm::Sha512),
            "9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043"
        );
        assert_eq!(
            hash("hello", Algorithm::Sha1),
            "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
        );
    }

    /// The journey's input, under the algorithm it starts on.
    #[test]
    fn hash_of_hello_world() {
        assert_eq!(
            hash("Hello, World!", Algorithm::Sha256),
            "dffd6021bb2bd5b0af676290809ec3a53191dd81c7f70a4b28688a362182986f"
        );
        assert_eq!(
            hash("Hello, World!", Algorithm::Sha1),
            "0a0a9f2a6772942557ab5355d76af442f8f65e01"
        );
    }

    /// The text is hashed as UTF-8 bytes, an emoji included.
    #[test]
    fn hash_of_unicode_is_over_its_utf8_bytes() {
        assert_eq!(
            hash("Hello, World! 🌍", Algorithm::Sha256),
            "08aa487fa1fb0b6feaacaa26733e5ca2c3490a2a89426d18b0aaa50338b849df"
        );
        assert_eq!(
            hash("Hello, World! 🌍", Algorithm::Sha1),
            "e136de8a45588eafd7932bcc0ecc9dd7bf36f0bd"
        );
    }

    #[test]
    fn hash_of_large_input() {
        assert_eq!(
            hash(&"a".repeat(10000), Algorithm::Sha256),
            "27dd1f61b867b6a0f6e9d8a41c43231de52107e53ae424de8f847b821db4b711"
        );
    }

    #[test]
    fn each_algorithm_gives_a_different_digest_in_lowercase_hex() {
        let digests: Vec<String> = ALGORITHM_NAMES
            .iter()
            .map(|name| hash("test", Algorithm::from_name(name).unwrap()))
            .collect();
        for (i, digest) in digests.iter().enumerate() {
            assert!(
                digest
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            );
            assert!(!digests[..i].contains(digest), "{digest}");
        }
        assert_eq!(digests[0], "098f6bcd4621d373cade4e832627b4f6");
    }

    #[test]
    fn four_algorithms_and_sha_256_is_the_default() {
        assert_eq!(ALGORITHM_NAMES, ["MD5", "SHA-1", "SHA-256", "SHA-512"]);
        assert_eq!(DEFAULT_ALGORITHM, "SHA-256");
        assert!(ALGORITHM_NAMES.contains(&DEFAULT_ALGORITHM));
    }

    #[test]
    fn a_name_is_its_algorithm_and_any_other_is_none() {
        assert_eq!(Algorithm::from_name("MD5"), Some(Algorithm::Md5));
        assert_eq!(Algorithm::from_name("SHA-1"), Some(Algorithm::Sha1));
        assert_eq!(Algorithm::from_name("SHA-256"), Some(Algorithm::Sha256));
        assert_eq!(Algorithm::from_name("SHA-512"), Some(Algorithm::Sha512));
        assert_eq!(Algorithm::from_name("sha-256"), None);
        assert_eq!(Algorithm::from_name("SHA-384"), None);
    }
}
