mod md5;

/// Compute the MD5 hash of a UTF-8 string, returned as lowercase hex.
pub fn md5(input: &str) -> String {
    let digest = md5::compute(input.as_bytes());
    logic_shared::bytes_to_hex(&digest)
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
            (
                &"1234567890".repeat(8),
                "57edf4a22be3c955ac49da2e2107b67a",
            ),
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
}
