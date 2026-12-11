use crate::blowfish::Blowfish;

/// `OrpheanBeholderScryDoubt` as big-endian u32 words
const CTEXT: [u32; 6] = [
    0x4f72_7068,
    0x6561_6e42,
    0x6568_6f6c,
    0x6465_7253,
    0x6372_7944,
    0x6f75_6274,
];

/// bcrypt custom base64 alphabet
const BCRYPT_BASE64: &[u8] = b"./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// Encode bytes using bcrypt's custom base64 alphabet (no padding, MSB-first).
/// Uses the same bit ordering as standard base64 but with bcrypt's character set:
/// `./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789`
pub(crate) fn bcrypt_base64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let mut group = [0u8; 4];
        group[1..=chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes(group);
        // A chunk of n bytes takes n + 1 characters
        for shift in [18, 12, 6, 0].into_iter().take(chunk.len() + 1) {
            out.push(char::from(BCRYPT_BASE64[((bits >> shift) & 0x3f) as usize]));
        }
    }
    out
}

/// Decode the salt of a hash: 22 characters of bcrypt base64 to 16 bytes.
pub(crate) fn decode_salt(encoded: &[u8]) -> [u8; 16] {
    let mut salt = [0u8; 16];
    for (bytes, chars) in salt.chunks_mut(3).zip(encoded.chunks(4)) {
        let bits = (0..4).fold(0, |bits, i| {
            bits * 64 + chars.get(i).map_or(0, |&c| sextet(c))
        });
        bytes.copy_from_slice(&bits.to_be_bytes()[1..=bytes.len()]);
    }
    salt
}

/// The 6 bits a character stands for. A character outside the alphabet counts
/// as 0: such a hash matches nothing, since `verify` compares the salt as
/// written out again, which holds only the alphabet.
fn sextet(c: u8) -> u32 {
    (0u32..)
        .zip(BCRYPT_BASE64)
        .find_map(|(value, &letter)| (letter == c).then_some(value))
        .unwrap_or(0)
}

/// Hash a password using bcrypt with the given cost and salt.
/// Returns a bcrypt hash string in $2b$ format (60 chars total).
pub(crate) fn hash_password(password: &[u8], cost: u32, salt: &[u8; 16]) -> String {
    // Truncate password to 72 bytes, append null terminator
    let key: Vec<u8> = password.iter().copied().take(72).chain([0]).collect();

    // Create and set up Blowfish with Eksblowfish schedule
    let mut bf = Blowfish::new();
    bf.eks_setup(cost, salt, &key);

    // Encrypt CTEXT 64 times (3 pairs of u32)
    let mut ctext = CTEXT;
    for _ in 0..64 {
        // Encrypt each of the 3 pairs
        for pair in 0..3 {
            (ctext[pair * 2], ctext[pair * 2 + 1]) =
                bf.encrypt(ctext[pair * 2], ctext[pair * 2 + 1]);
        }
    }

    // Convert ctext to bytes (big-endian), then truncate to 23 bytes
    let mut hash_bytes = Vec::with_capacity(24);
    for w in &ctext {
        hash_bytes.extend_from_slice(&w.to_be_bytes());
    }
    hash_bytes.truncate(23);

    // Encode salt and hash using bcrypt base64
    let salt_encoded = bcrypt_base64_encode(salt); // 22 chars
    let hash_encoded = bcrypt_base64_encode(&hash_bytes); // 31 chars

    // Format: $2b$XX$<22-char-salt><31-char-hash>
    format!("$2b${cost:02}${salt_encoded}{hash_encoded}")
}

/// The cost and salt of a hash string, or `None` when it is not a bcrypt hash.
/// Format: `$2b$XX$` then 53 characters of salt and hash.
fn parse(hash_str: &str) -> Option<(u32, [u8; 16])> {
    // A bcrypt hash is ASCII throughout, and `hash_password` only emits ASCII,
    // so a non-ASCII hash can never match: refuse it before hashing at its cost.
    if hash_str.len() != 60 || !hash_str.is_ascii() {
        return None;
    }
    let bytes = hash_str.as_bytes();
    if bytes[0] != b'$' {
        return None;
    }
    // Check version ($2a$, $2b$, $2y$)
    if bytes[1] != b'2' || !matches!(bytes[2], b'a' | b'b' | b'y') || bytes[3] != b'$' {
        return None;
    }
    let cost = hash_str.get(4..6)?.parse::<u32>().ok()?;
    if bytes[6] != b'$' {
        return None;
    }
    // Remaining 53 chars: 22 salt + 31 hash
    Some((cost, decode_salt(&bytes[7..29])))
}

/// Verify a password against a bcrypt hash string.
/// Supports $2a$, $2b$, $2y$ versions.
///
/// Openwall's `crypt_blowfish` changes the key setup of a `$2a$` hash for some passwords (its
/// "safety measure"). That needs a password byte of 0xff, which valid UTF-8 never holds, and the
/// only caller passes a `&str`, so it is not reproduced. The result of the pre-2011
/// sign-extension bug (`$2x$` in Openwall) is refused on purpose: distinct passwords collide
/// under it.
pub(crate) fn verify(password: &[u8], hash_str: &str) -> bool {
    let Some((cost, salt)) = parse(hash_str) else {
        return false;
    };

    // Re-hash with the same salt and cost. hash_password always emits $2b$,
    // so compare only the salt+hash portion (bytes 7..60) to accept $2a$ /
    // $2b$ / $2y$ inputs uniformly — the algorithm is identical across all
    // three; the version tag is metadata about the producing implementation.
    let candidate = hash_password(password, cost, &salt);
    constant_time_eq(&hash_str.as_bytes()[7..], &candidate.as_bytes()[7..])
}

/// Constant-time byte slice comparison
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip() {
        let data = b"hello world!";
        let encoded = bcrypt_base64_encode(data);
        let decoded = decode_salt(encoded.as_bytes());
        assert_eq!(&decoded[..data.len()], data.as_slice());
    }

    #[test]
    fn base64_salt_roundtrip() {
        let salt = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let encoded = bcrypt_base64_encode(&salt);
        assert_eq!(encoded.len(), 22); // 16 bytes -> 22 base64 chars
        let decoded = decode_salt(encoded.as_bytes());
        assert_eq!(decoded, salt);
    }

    #[test]
    fn hash_produces_valid_format() {
        let salt = [0u8; 16];
        let hash = hash_password(b"password", 4, &salt);
        assert!(
            hash.starts_with("$2b$04$"),
            "hash should start with $2b$04$, got: {hash}"
        );
        assert_eq!(
            hash.len(),
            60,
            "hash should be 60 chars, got: {} ({hash})",
            hash.len()
        );
    }

    #[test]
    fn hash_and_verify_correct_password() {
        let salt = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        let hash = hash_password(b"correcthorsebatterystaple", 4, &salt);
        assert!(
            verify(b"correcthorsebatterystaple", &hash),
            "correct password should verify"
        );
    }

    #[test]
    fn verify_wrong_password_fails() {
        let salt = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        let hash = hash_password(b"correcthorsebatterystaple", 4, &salt);
        assert!(
            !verify(b"wrongpassword", &hash),
            "wrong password should not verify"
        );
    }

    #[test]
    fn different_passwords_produce_different_hashes() {
        let salt = [42u8; 16];
        let h1 = hash_password(b"password1", 4, &salt);
        let h2 = hash_password(b"password2", 4, &salt);
        assert_ne!(h1, h2);
    }

    #[test]
    fn different_costs_produce_different_hashes() {
        let salt = [7u8; 16];
        let h4 = hash_password(b"password", 4, &salt);
        let h5 = hash_password(b"password", 5, &salt);
        assert_ne!(h4, h5);
        assert!(h4.starts_with("$2b$04$"));
        assert!(h5.starts_with("$2b$05$"));
    }

    /// Refused by `parse`, so `verify` never hashes it at its cost.
    #[test]
    fn a_non_ascii_hash_is_refused_without_hashing() {
        let mut hash = String::from("$2b$31$");
        hash.push_str(&"a".repeat(21));
        hash.push('é');
        hash.push_str(&"a".repeat(60 - hash.len()));
        assert_eq!(hash.len(), 60);
        assert!(!hash.is_char_boundary(29));
        assert_eq!(parse(&hash), None);
        let valid = "$2b$31$aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        assert_eq!(parse(valid).map(|(cost, _)| cost), Some(31));
    }

    #[test]
    fn verify_invalid_hash_returns_false() {
        assert!(!verify(b"password", "not-a-hash"));
        assert!(!verify(b"password", "$2b$04$tooshort"));
    }

    /// `$2a$` and `$2y$` use the same algorithm as `$2b$` — only the version tag
    /// differs. Real-world hashes from other libraries are usually `$2a$`;
    /// verify must accept them.
    #[test]
    fn verify_accepts_2a_and_2y_hashes() {
        let known_2a = "$2a$06$DCq7YPn5Rq63x1Lad4cll.TV4S6ytwfsfvkgY8jIucDrjc8deX1s.";
        assert!(
            verify(b"", known_2a),
            "$2a$ hash with correct password should verify"
        );
        assert!(
            !verify(b"wrong", known_2a),
            "$2a$ hash with wrong password should not verify"
        );

        // Manufacture a $2y$ variant of the same hash (same algorithm, different tag).
        let known_2y = format!("$2y${}", known_2a.trim_start_matches("$2a$"));
        assert!(
            verify(b"", &known_2y),
            "$2y$ hash with correct password should verify"
        );
    }

    // The rows below come from Openwall's crypt_blowfish 1.3
    // (https://www.openwall.com/crypt/crypt_blowfish-1.3.tar.gz, SHA-256
    // 83fa01fca6996fe8d882b7f8e9ba0305a5664936100b01481ea3c6a8ce8d72fd),
    // file wrapper.c, `tests[][3]` under `#ifdef TEST`. Every row is
    // {hash, password}: crypt(password, hash) must return `hash`. The
    // passwords are raw bytes, most of them not valid UTF-8, so they go to
    // the byte-level `verify` here (the wasm entry takes a `&str`).
    const PW_FF_FF_A3: &[u8] = b"\xff\xff\xa3";
    const PW_A3: &[u8] = b"\xa3";
    const PW_FF_A3_345: &[u8] = b"\xff\xa3345";
    const PW_LONG_FF: &[u8] = b"\xff\xa334\xff\xff\xff\xa3345";

    /// Rows of the table that `verify` must accept, by version tag.
    #[test]
    fn openwall_rows_verify() {
        let pw_aa = [&[0xaau8; 72][..], b"chars after 72 are ignored as usual"].concat();
        let pw_aa55 = [0xaau8, 0x55].repeat(36);
        let pw_55aaff = [0x55u8, 0xaa, 0xff].repeat(24);
        let rows: &[(&str, &[u8])] = &[
            ("$2a$05$CCCCCCCCCCCCCCCCCCCCC.E5YPO9kmyuRGyh0XouQYb4YMJKvyOeW", b"U*U"),
            ("$2a$05$CCCCCCCCCCCCCCCCCCCCC.VGOzA784oUp/Z0DY336zx7pLYAy0lwK", b"U*U*"),
            ("$2a$05$XXXXXXXXXXXXXXXXXXXXXOAcXxm9kjPGEMsLznoKqmqw7tc8WCx4a", b"U*U*U"),
            (
                "$2a$05$abcdefghijklmnopqrstuu5s2v8.iXieOjg/.AySBTTZIIVFJeBui",
                b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789chars after 72 are ignored",
            ),
            ("$2a$05$CCCCCCCCCCCCCCCCCCCCC.7uG0VCzI2bS7j6ymqJi9CdcdxiRTWNy", b""),
            ("$2y$05$/OK.fbVrR/bpIqNJ5ianF.CE5elHaaO4EbggVDjb8P19RukzXSM3e", PW_FF_FF_A3),
            ("$2b$05$/OK.fbVrR/bpIqNJ5ianF.CE5elHaaO4EbggVDjb8P19RukzXSM3e", PW_FF_FF_A3),
            ("$2y$05$/OK.fbVrR/bpIqNJ5ianF.o./n25XVfn6oAPaUvHe.Csk4zRfsYPi", PW_LONG_FF),
            ("$2y$05$/OK.fbVrR/bpIqNJ5ianF.Sa7shbm4.OzKpvFnX1pQLmQW96oUlCq", PW_A3),
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.Sa7shbm4.OzKpvFnX1pQLmQW96oUlCq", PW_A3),
            ("$2b$05$/OK.fbVrR/bpIqNJ5ianF.Sa7shbm4.OzKpvFnX1pQLmQW96oUlCq", PW_A3),
            ("$2y$05$/OK.fbVrR/bpIqNJ5ianF.nRht2l/HRhr6zmCp9vYUvvsqynflf9e", PW_FF_A3_345),
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.nRht2l/HRhr6zmCp9vYUvvsqynflf9e", PW_FF_A3_345),
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.6IflQkJytoRVc1yuaNtHfiuq.FRlSIS", b"\xa3ab"),
            ("$2y$05$/OK.fbVrR/bpIqNJ5ianF.6IflQkJytoRVc1yuaNtHfiuq.FRlSIS", b"\xa3ab"),
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.swQOIzjOiJ9GHEPuhEkvqrUyvWhEMx6", &pw_aa),
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.R9xrDjiycxMbQE2bp.vgqlYpW5wx2yy", &pw_aa55),
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.9tQZzcJfm3uj2NvJ/n5xkhpqLrMpWCe", &pw_55aaff),
        ];
        for (hash, password) in rows {
            assert!(
                verify(password, hash),
                "{hash} should verify for {password:02x?}"
            );
        }
    }

    /// Rows that must NOT verify: results of the sign-extension bug (`$2x$`
    /// in Openwall's table) are refused for every version.
    #[test]
    fn openwall_rows_that_must_not_verify() {
        let x_of_a3 = "/OK.fbVrR/bpIqNJ5ianF.CE5elHaaO4EbggVDjb8P19RukzXSM3e";
        let x_of_short = "/OK.fbVrR/bpIqNJ5ianF.o./n25XVfn6oAPaUvHe.Csk4zRfsYPi";
        assert!(
            !verify(PW_A3, &format!("$2a$05${x_of_a3}")),
            "$2a$ must not accept the buggy hash of 0xa3"
        );
        assert!(!verify(b"1\xa3345", &format!("$2a$05${x_of_short}")));
        assert!(!verify(PW_FF_A3_345, &format!("$2a$05${x_of_short}")));
        // `$2x$` (the buggy expansion itself) is not a supported version.
        assert!(!verify(PW_A3, &format!("$2x$05${x_of_a3}")));
        assert!(!verify(PW_FF_FF_A3, &format!("$2x$05${x_of_a3}")));
    }

    /// Test against known bcrypt test vectors.
    /// Vector from: <https://www.openwall.com/crypt/>
    /// password: "" (empty), cost: 6
    /// expected: $2a$06$DCq7YPn5Rq63x1Lad4cll.TV4S6ytwfsfvkgY8jIucDrjc8deX1s.
    #[test]
    fn known_test_vector_empty_password() {
        let known_hash = "$2a$06$DCq7YPn5Rq63x1Lad4cll.TV4S6ytwfsfvkgY8jIucDrjc8deX1s.";
        let salt = decode_salt(&known_hash.as_bytes()[7..29]);
        let our_hash = hash_password(b"", 6, &salt);
        assert_eq!(
            our_hash.as_bytes()[7..],
            known_hash.as_bytes()[7..],
            "hash mismatch:\n  our:   {our_hash}\n  known: {known_hash}"
        );
    }

    /// Test vector: password="a", cost=6
    /// expected: $2a$06$m0CrhHm10qJ3lXRY.5zDGO3rS2KdeeWLuGmsfGlMfOxih58VYVfxe
    #[test]
    fn known_test_vector_single_char() {
        let known_hash = "$2a$06$m0CrhHm10qJ3lXRY.5zDGO3rS2KdeeWLuGmsfGlMfOxih58VYVfxe";
        let salt = decode_salt(&known_hash.as_bytes()[7..29]);
        let our_hash = hash_password(b"a", 6, &salt);
        assert_eq!(
            our_hash.as_bytes()[7..],
            known_hash.as_bytes()[7..],
            "hash mismatch:\n  our:   {our_hash}\n  known: {known_hash}"
        );
    }
}
