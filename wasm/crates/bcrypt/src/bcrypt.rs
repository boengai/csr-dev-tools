use crate::blowfish::Blowfish;

/// "OrpheanBeholderScryDoubt" as big-endian u32 words
const CTEXT: [u32; 6] = [
    0x4f727068, 0x65616e42, 0x65686f6c, 0x64657253, 0x63727944, 0x6f756274,
];

/// bcrypt custom base64 alphabet
const BCRYPT_BASE64: &[u8] = b"./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// Encode bytes using bcrypt's custom base64 alphabet (no padding, MSB-first).
/// Uses the same bit ordering as standard base64 but with bcrypt's character set:
/// `./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789`
pub(crate) fn bcrypt_base64_encode(data: &[u8]) -> String {
    let n = data.len();
    let out_len = (n * 4 + 2) / 3;
    let mut out = Vec::with_capacity(out_len);
    let mut i = 0;
    while i < n {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < n { data[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < n { data[i + 2] as u32 } else { 0 };

        // Standard base64 MSB-first packing: take 6 bits at a time from the combined 24-bit group
        let c0 = (b0 >> 2) & 0x3f;
        let c1 = ((b0 << 4) | (b1 >> 4)) & 0x3f;
        let c2 = ((b1 << 2) | (b2 >> 6)) & 0x3f;
        let c3 = b2 & 0x3f;

        out.push(BCRYPT_BASE64[c0 as usize]);
        out.push(BCRYPT_BASE64[c1 as usize]);
        if i + 1 < n {
            out.push(BCRYPT_BASE64[c2 as usize]);
        }
        if i + 2 < n {
            out.push(BCRYPT_BASE64[c3 as usize]);
        }

        i += 3;
    }
    // SAFETY: all bytes are from BCRYPT_BASE64 which is ASCII
    unsafe { String::from_utf8_unchecked(out) }
}

/// Decode bcrypt base64 string back to bytes.
/// Uses MSB-first bit ordering (same as standard base64) with bcrypt's alphabet.
pub(crate) fn bcrypt_base64_decode(encoded: &str) -> Vec<u8> {
    // Build reverse lookup table
    let mut table = [0xffu8; 256];
    for (i, &c) in BCRYPT_BASE64.iter().enumerate() {
        table[c as usize] = i as u8;
    }

    let bytes = encoded.as_bytes();
    let n = bytes.len();
    let mut out = Vec::with_capacity((n * 3) / 4);
    let mut i = 0;
    while i < n {
        let c0 = table[bytes[i] as usize] as u32;
        let c1 = if i + 1 < n { table[bytes[i + 1] as usize] as u32 } else { 0 };
        let c2 = if i + 2 < n { table[bytes[i + 2] as usize] as u32 } else { 0 };
        let c3 = if i + 3 < n { table[bytes[i + 3] as usize] as u32 } else { 0 };

        // Reverse MSB-first: reconstruct bytes from 6-bit values
        let b0 = (c0 << 2) | (c1 >> 4);
        let b1 = ((c1 & 0xf) << 4) | (c2 >> 2);
        let b2 = ((c2 & 0x3) << 6) | c3;

        out.push(b0 as u8);
        if i + 2 < n {
            out.push(b1 as u8);
        }
        if i + 3 < n {
            out.push(b2 as u8);
        }

        i += 4;
    }
    out
}

/// The key bcrypt uses: the password cut to 72 bytes, then a null terminator.
fn password_key(password: &[u8]) -> Vec<u8> {
    let pw_len = password.len().min(72);
    let mut key = Vec::with_capacity(pw_len + 1);
    key.extend_from_slice(&password[..pw_len]);
    key.push(0u8);
    key
}

/// Hash a password using bcrypt with the given cost and salt.
/// Returns a bcrypt hash string in $2b$ format (60 chars total).
pub(crate) fn hash_password(password: &[u8], cost: u32, salt: &[u8; 16]) -> String {
    hash_with(password, cost, salt, false)
}

/// `hash_password`, optionally with Openwall's `$2a$` safety measure (see
/// `Blowfish::eks_setup`). Pass `true` only for a password the measure applies to
/// (`Blowfish::safety_tweak_applies`): Openwall leaves every other password untouched.
fn hash_with(password: &[u8], cost: u32, salt: &[u8; 16], safety_tweak: bool) -> String {
    let key = password_key(password);

    // Create and set up Blowfish with Eksblowfish schedule
    let mut bf = Blowfish::new();
    bf.eks_setup(cost, salt, &key, safety_tweak);

    // Encrypt CTEXT 64 times (3 pairs of u32)
    let mut ctext = CTEXT;
    for _ in 0..64 {
        // Encrypt each of the 3 pairs
        for pair in 0..3 {
            (ctext[pair * 2], ctext[pair * 2 + 1]) = bf.encrypt(ctext[pair * 2], ctext[pair * 2 + 1]);
        }
    }

    // Convert ctext to bytes (big-endian), then truncate to 23 bytes
    let mut hash_bytes = Vec::with_capacity(24);
    for w in &ctext {
        hash_bytes.extend_from_slice(&w.to_be_bytes());
    }
    hash_bytes.truncate(23);

    // Encode salt and hash using bcrypt base64
    let salt_encoded = bcrypt_base64_encode(salt);   // 22 chars
    let hash_encoded = bcrypt_base64_encode(&hash_bytes); // 31 chars

    // Format: $2b$XX$<22-char-salt><31-char-hash>
    format!("$2b${:02}${}{}", cost, salt_encoded, hash_encoded)
}

/// Verify a password against a bcrypt hash string.
/// Supports $2a$, $2b$, $2y$ versions.
///
/// `$2b$` and `$2y$` use the plain computation. `$2a$` matches when the plain
/// computation matches (hashes from OpenBSD-style libraries) or when Openwall's
/// safety-tweaked computation does (hashes from Openwall's crypt_blowfish), the
/// second one only for a password the tweak changes. The sign-extended result of
/// the pre-2011 buggy code (`$2x$` in Openwall) is never accepted: distinct passwords
/// collide under it, and Openwall refuses it on purpose.
pub(crate) fn verify(password: &[u8], hash_str: &str) -> bool {
    // Parse hash string
    // Format: $2b$XX$<53 chars of salt+hash>
    if hash_str.len() != 60 {
        return false;
    }
    let bytes = hash_str.as_bytes();
    if bytes[0] != b'$' {
        return false;
    }
    // Check version ($2a$, $2b$, $2y$)
    if bytes[1] != b'2' || !matches!(bytes[2], b'a' | b'b' | b'y') || bytes[3] != b'$' {
        return false;
    }
    // Parse cost
    let cost_str = &hash_str[4..6];
    let cost: u32 = match cost_str.parse() {
        Ok(c) => c,
        Err(_) => return false,
    };
    if bytes[6] != b'$' {
        return false;
    }
    // Remaining 53 chars: 22 salt + 31 hash
    let rest = &hash_str[7..];
    if rest.len() != 53 {
        return false;
    }
    let salt_encoded = &rest[..22];
    // Decode salt
    let salt_bytes = bcrypt_base64_decode(salt_encoded);
    if salt_bytes.len() < 16 {
        return false;
    }
    let salt: [u8; 16] = match salt_bytes[..16].try_into() {
        Ok(s) => s,
        Err(_) => return false,
    };

    // Re-hash with the same salt and cost. hash_password always emits $2b$,
    // so compare only the salt+hash portion (bytes 7..60) to accept $2a$ /
    // $2b$ / $2y$ inputs uniformly — the algorithm is identical across all
    // three; the version tag is metadata about the producing implementation.
    let candidate = hash_password(password, cost, &salt);
    if constant_time_eq(&hash_str.as_bytes()[7..], &candidate.as_bytes()[7..]) {
        return true;
    }
    if bytes[2] == b'a' && Blowfish::safety_tweak_applies(&password_key(password)) {
        let tweaked = hash_with(password, cost, &salt, true);
        return constant_time_eq(&hash_str.as_bytes()[7..], &tweaked.as_bytes()[7..]);
    }
    false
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
        let decoded = bcrypt_base64_decode(&encoded);
        assert_eq!(&decoded[..data.len()], data.as_slice());
    }

    #[test]
    fn base64_salt_roundtrip() {
        let salt = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let encoded = bcrypt_base64_encode(&salt);
        assert_eq!(encoded.len(), 22); // 16 bytes -> 22 base64 chars
        let decoded = bcrypt_base64_decode(&encoded);
        assert_eq!(&decoded[..16], &salt);
    }

    #[test]
    fn hash_produces_valid_format() {
        let salt = [0u8; 16];
        let hash = hash_password(b"password", 4, &salt);
        assert!(hash.starts_with("$2b$04$"), "hash should start with $2b$04$, got: {}", hash);
        assert_eq!(hash.len(), 60, "hash should be 60 chars, got: {} ({})", hash.len(), hash);
    }

    #[test]
    fn hash_and_verify_correct_password() {
        let salt = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        let hash = hash_password(b"correcthorsebatterystaple", 4, &salt);
        assert!(verify(b"correcthorsebatterystaple", &hash), "correct password should verify");
    }

    #[test]
    fn verify_wrong_password_fails() {
        let salt = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        let hash = hash_password(b"correcthorsebatterystaple", 4, &salt);
        assert!(!verify(b"wrongpassword", &hash), "wrong password should not verify");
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

    #[test]
    fn verify_invalid_hash_returns_false() {
        assert!(!verify(b"password", "not-a-hash"));
        assert!(!verify(b"password", "$2b$04$tooshort"));
    }

    /// $2a$ and $2y$ use the same algorithm as $2b$ — only the version tag
    /// differs. Real-world hashes from other libraries are usually $2a$;
    /// verify must accept them.
    #[test]
    fn verify_accepts_2a_and_2y_hashes() {
        let known_2a = "$2a$06$DCq7YPn5Rq63x1Lad4cll.TV4S6ytwfsfvkgY8jIucDrjc8deX1s.";
        assert!(verify(b"", known_2a), "$2a$ hash with correct password should verify");
        assert!(!verify(b"wrong", known_2a), "$2a$ hash with wrong password should not verify");

        // Manufacture a $2y$ variant of the same hash (same algorithm, different tag).
        let known_2y = format!("$2y${}", &known_2a[4..]);
        assert!(verify(b"", &known_2y), "$2y$ hash with correct password should verify");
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
            // 0xff 0xff 0xa3 is one of the passwords the `$2a$` safety measure changes.
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.nqd1wy.pTMdcvrRWxyiGL2eMz.2a85.", PW_FF_FF_A3),
            ("$2a$05$/OK.fbVrR/bpIqNJ5ianF.ZC1JEJ8Z4gPfpe1JOr/oyPXTWl9EFd.", PW_LONG_FF),
            // The same passwords under the correct expansion, which `$2y$`/`$2b$` use.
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
            assert!(verify(password, hash), "{hash} should verify for {password:02x?}");
        }
    }

    /// Rows that must NOT verify: results of the sign-extension bug (`$2x$`
    /// in Openwall's table) are refused for every version, and the safety
    /// tweak is used for `$2a$` only.
    #[test]
    fn openwall_rows_that_must_not_verify() {
        let x_of_a3 = "/OK.fbVrR/bpIqNJ5ianF.CE5elHaaO4EbggVDjb8P19RukzXSM3e";
        let x_of_short = "/OK.fbVrR/bpIqNJ5ianF.o./n25XVfn6oAPaUvHe.Csk4zRfsYPi";
        let tweaked = "/OK.fbVrR/bpIqNJ5ianF.nqd1wy.pTMdcvrRWxyiGL2eMz.2a85.";
        // The buggy result for 0xa3, 1 0xa3 3 4 5 and 0xff 0xa3 3 4 5 must not match a `$2a$` hash:
        // distinct passwords collide under it, which Openwall refuses on purpose.
        assert!(!verify(PW_A3, &format!("$2a$05${x_of_a3}")), "$2a$ must not accept the buggy hash of 0xa3");
        assert!(!verify(b"1\xa3345", &format!("$2a$05${x_of_short}")));
        assert!(!verify(PW_FF_A3_345, &format!("$2a$05${x_of_short}")));
        // `$2x$` (the buggy expansion itself) is not a supported version.
        assert!(!verify(PW_A3, &format!("$2x$05${x_of_a3}")));
        assert!(!verify(PW_FF_FF_A3, &format!("$2x$05${x_of_a3}")));
        // The tweaked hash belongs to `$2a$` only: `$2y$`/`$2b$` never use the tweak.
        assert!(!verify(PW_FF_FF_A3, &format!("$2y$05${tweaked}")));
        assert!(!verify(PW_FF_FF_A3, &format!("$2b$05${tweaked}")));
        // And to its own password only.
        assert!(!verify(PW_A3, &format!("$2a$05${tweaked}")));
        assert!(!verify(b"", &format!("$2a$05${tweaked}")));
    }

    /// Which passwords the safety tweak changes: a byte of 0x80 or more after the first
    /// of a 4-byte key word, with every byte before it in the word being 0xff.
    #[test]
    fn safety_tweak_applies_only_to_the_collision_passwords() {
        let applies = |pw: &[u8]| Blowfish::safety_tweak_applies(&password_key(pw));
        assert!(applies(PW_FF_FF_A3));
        assert!(applies(PW_LONG_FF));
        assert!(applies(&[0xff; 72]));
        assert!(!applies(b""));
        assert!(!applies(b"password"));
        assert!(!applies(PW_A3), "0xa3 alone: the buggy and correct words differ");
        assert!(!applies(PW_FF_A3_345), "a later byte overwrites a non-0xff byte");
        assert!(!applies(b"\xa3ab"));
        assert!(!applies("héllo wörld ✓ 日本語 😀".as_bytes()));
    }

    /// Valid UTF-8 never holds 0xff, so no password the wasm entry can receive
    /// (a `&str`) gets the tweak: sweep every scalar value (stepping through the
    /// range) at each alignment in a key word, alone and repeated.
    #[test]
    fn safety_tweak_never_applies_to_valid_utf8() {
        let applies = |pw: &str| Blowfish::safety_tweak_applies(&password_key(pw.as_bytes()));
        for cp in (0x80u32..=0x10_ffff).step_by(7) {
            let Some(c) = char::from_u32(cp) else { continue };
            for prefix in ["", "a", "ab", "abc"] {
                assert!(!applies(&format!("{prefix}{c}")), "U+{cp:04X} after {prefix:?}");
                assert!(!applies(&format!("{prefix}{c}{c}{c}")), "U+{cp:04X}x3 after {prefix:?}");
            }
        }
    }

    /// The plain check stays for `$2a$`: a `$2a$` hash from an OpenBSD-style
    /// library has no tweak, and its hash for these passwords equals the
    /// `$2y$` row. Openwall's own crypt would refuse these two (it tweaks
    /// every `$2a$` hash), so they are the price of keeping those hashes working.
    #[test]
    fn plain_2a_check_stays_for_tweak_passwords() {
        let x_of_a3 = "/OK.fbVrR/bpIqNJ5ianF.CE5elHaaO4EbggVDjb8P19RukzXSM3e";
        let x_of_short = "/OK.fbVrR/bpIqNJ5ianF.o./n25XVfn6oAPaUvHe.Csk4zRfsYPi";
        assert!(verify(PW_FF_FF_A3, &format!("$2a$05${x_of_a3}")));
        assert!(verify(PW_LONG_FF, &format!("$2a$05${x_of_short}")));
    }

    /// Test against known bcrypt test vectors.
    /// Vector from: https://www.openwall.com/crypt/
    /// password: "" (empty), cost: 6
    /// expected: $2a$06$DCq7YPn5Rq63x1Lad4cll.TV4S6ytwfsfvkgY8jIucDrjc8deX1s.
    #[test]
    fn known_test_vector_empty_password() {
        let known_hash = "$2a$06$DCq7YPn5Rq63x1Lad4cll.TV4S6ytwfsfvkgY8jIucDrjc8deX1s.";
        let salt_encoded = &known_hash[7..29];
        let salt_bytes = bcrypt_base64_decode(salt_encoded);
        let salt: [u8; 16] = salt_bytes[..16].try_into().unwrap();
        let our_hash = hash_password(b"", 6, &salt);
        eprintln!("our hash:    {}", our_hash);
        eprintln!("known hash:  {}", known_hash);
        assert_eq!(our_hash[7..], known_hash[7..],
            "hash mismatch:\n  our:   {}\n  known: {}", our_hash, known_hash);
    }

    /// Test vector: password="a", cost=6
    /// expected: $2a$06$m0CrhHm10qJ3lXRY.5zDGO3rS2KdeeWLuGmsfGlMfOxih58VYVfxe
    #[test]
    fn known_test_vector_single_char() {
        let known_hash = "$2a$06$m0CrhHm10qJ3lXRY.5zDGO3rS2KdeeWLuGmsfGlMfOxih58VYVfxe";
        let salt_encoded = &known_hash[7..29];
        let salt_bytes = bcrypt_base64_decode(salt_encoded);
        let salt: [u8; 16] = salt_bytes[..16].try_into().unwrap();
        let our_hash = hash_password(b"a", 6, &salt);
        eprintln!("our hash:    {}", our_hash);
        eprintln!("known hash:  {}", known_hash);
        assert_eq!(our_hash[7..], known_hash[7..],
            "hash mismatch:\n  our:   {}\n  known: {}", our_hash, known_hash);
    }
}
