//! Blobs built by hand to break a reader: sizes from the integers inside them, curves, types
//! that disagree with their line, and every way of cut short or claiming too much.

use super::*;

#[test]
fn an_rsa_modulus_is_measured_from_its_first_set_bit() {
    let cases: [(&[u8], usize); 9] = [
        (&[], 0),
        (&[0], 0),
        (&[0, 0, 0], 0),
        (&[1], 1),
        (&[0x80], 8),
        (&[0x7f], 7),
        (&[0, 0, 0x01, 0xff], 9),
        (&[0, 0xff, 0, 0], 24),
        (&[0x40, 0, 0, 0, 0, 0, 0, 0], 63),
    ];
    for (modulus, bits) in cases {
        let line = line_of("ssh-rsa", &[b"ssh-rsa", &[1, 0, 1], modulus]);
        assert_eq!(read_key(&line).bits, bits, "{modulus:?}");
    }
}

#[test]
fn a_dss_key_is_measured_by_its_first_integer() {
    let line = line_of("ssh-dss", &[b"ssh-dss", &[0, 0x10], &[0xff; 40]]);
    assert_eq!(read_key(&line).bits, 5);
}

#[test]
fn a_curve_sets_the_bits_of_a_key_of_any_curve_type() {
    let cases = [
        ("nistp256", 256),
        ("nistp384", 384),
        ("nistp521", 521),
        ("nistp224", 256),
        ("", 256),
        ("NISTP521", 256),
        ("\u{feff}nistp384", 384),
    ];
    for key_type in [
        "ecdsa-sha2-nistp256",
        "ecdsa-sha2-nistp521",
        "sk-ecdsa-sha2-nistp256@openssh.com",
    ] {
        for (curve, bits) in cases {
            let line = line_of(key_type, &[key_type.as_bytes(), curve.as_bytes(), &[4; 65]]);
            assert_eq!(read_key(&line).bits, bits, "{key_type} {curve:?}");
        }
    }
    // The ed25519 of a security key is 256 bits, with nothing read after its type.
    let line = line_of(
        "sk-ssh-ed25519@openssh.com",
        &[b"sk-ssh-ed25519@openssh.com"],
    );
    assert_eq!(read_key(&line).bits, 256);
}

#[test]
fn a_blob_that_names_another_type_than_its_line_is_no_key() {
    let blob = ED25519.line.split(' ').nth(1).unwrap();
    for key_type in [
        "ssh-rsa",
        "ssh-dss",
        "ecdsa-sha2-nistp256",
        "sk-ssh-ed25519@openssh.com",
    ] {
        assert_eq!(
            refused(&format!("{key_type} {blob} c")),
            Failure::Unrecognised,
            "{key_type}"
        );
    }
    // `TextDecoder` drops one byte order mark and no more, and reads bad bytes as U+FFFD.
    let named = |name: &[u8]| line_of("ssh-ed25519", &[name, &[7; 32]]);
    assert!(analyze(&named(b"\xef\xbb\xbfssh-ed25519")).is_ok());
    for name in [
        &b"\xef\xbb\xbf\xef\xbb\xbfssh-ed25519"[..],
        b"ssh-ed25519\xff",
        b"SSH-ED25519",
        b"ssh-ed25519 ",
        b"ssh-ed2551",
        b"",
    ] {
        assert_eq!(refused(&named(name)), Failure::Unrecognised, "{name:?}");
    }
}

#[test]
fn a_blob_cut_short_or_claiming_too_much_is_no_key_and_no_panic() {
    let whole = [&b"ssh-rsa"[..], &[1, 0, 1], &[0x80; 256]];
    let line = line_of("ssh-rsa", &whole);
    assert_eq!(read_key(&line).bits, 2048);
    let blob = logic_base64_codec::atob(line.split(' ').nth(1).unwrap()).unwrap();
    for stop in 0..blob.len() - 1 {
        let cut = format!("ssh-rsa {} c", btoa(&blob[..stop]));
        assert_eq!(refused(&cut), Failure::Unrecognised, "cut at {stop}");
    }
    // One byte fewer than the modulus claims, and a claim of four billion.
    let short = format!("ssh-rsa {} c", btoa(&blob[..blob.len() - 1]));
    assert_eq!(refused(&short), Failure::Unrecognised);
    for claim in [u32::MAX, 0x8000_0000, 0x7fff_ffff] {
        let mut greedy = blob.clone();
        greedy[4 + 7 + 4 + 3..4 + 7 + 4 + 3 + 4].copy_from_slice(&claim.to_be_bytes());
        assert_eq!(
            refused(&format!("ssh-rsa {} c", btoa(&greedy))),
            Failure::Unrecognised
        );
    }
    // An exponent as long as the key leaves nothing for the modulus.
    let no_modulus = line_of("ssh-rsa", &[b"ssh-rsa", &[1; 300]]);
    assert_eq!(refused(&no_modulus), Failure::Unrecognised);
}

#[test]
fn trailing_bytes_after_the_pieces_are_ignored() {
    let mut pieces = vec![&b"ssh-rsa"[..], &[1, 0, 1], &[0x80; 128]];
    let plain = read_key(&line_of("ssh-rsa", &pieces));
    pieces.push(b"trailing");
    assert_eq!(read_key(&line_of("ssh-rsa", &pieces)).bits, plain.bits);
}

#[test]
fn the_fingerprint_is_of_the_bytes_and_not_of_their_text() {
    // A blob that is not UTF-8 still has the digests of its bytes.
    let line = line_of("ssh-ed25519", &[b"ssh-ed25519", &[0xff; 32]]);
    let info = read_key(&line);
    assert_eq!(info.md5.len(), 16 * 3 - 1);
    assert!(info.md5.split(':').all(|pair| {
        pair.len() == 2
            && pair
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    }));
    assert!(info.sha256.starts_with("SHA256:"));
    assert_eq!(info.sha256.len(), "SHA256:".len() + 43);
    assert!(!info.sha256.ends_with('='));
}

/// A deliberate difference. `main` looks a curve's name up in a plain object, so a name that
/// is a property of every object ("constructor", "toString") gives a bit size that is the text
/// of a function. The Tool gives the 256 of any name it does not know.
#[test]
fn a_curve_named_for_an_object_property_is_256_bits_not_the_text_of_a_function() {
    for curve in [
        "constructor",
        "__proto__",
        "toString",
        "hasOwnProperty",
        "valueOf",
    ] {
        let line = line_of(
            "ecdsa-sha2-nistp256",
            &[b"ecdsa-sha2-nistp256", curve.as_bytes(), &[4; 65]],
        );
        assert_eq!(read_key(&line).bits, 256, "{curve}");
    }
}
