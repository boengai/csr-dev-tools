//! `analyze` over the keys of `ssh-keygen` (its `-l` and `-l -E md5` give the fingerprints), over
//! `main`'s own journeys, and over what is hand-built to break a reader: the corpus of what `main`
//! answered is in `javascript`.

use logic_base64_codec::btoa;

use super::*;

mod blobs;
mod javascript;
mod size;

/// A key of `ssh-keygen`, and what `ssh-keygen -l` and `ssh-keygen -l -E md5` say of it.
struct Made {
    line: &'static str,
    key_type: &'static str,
    bits: usize,
    comment: &'static str,
    sha256: &'static str,
    md5: &'static str,
}

const RSA_1024: Made = Made {
    line: "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAAAgQC7EQrDYyGSjFZnlfQ6RH407m4Or+IKdQgt9VMkmkKNI0cWmcl/0wV11mXjjW6X/cD9Wf3KztaxseA92kQIxg92Dwcuzr1DM33LFHeDzg68UIeGJj+dgg/tahtJhsnTlE3F4YRmgsm3w63xCIyTHsW9NuHfycwRMfXLffCBT02rmQ== test-rsa-1024@example.com",
    key_type: "ssh-rsa",
    bits: 1024,
    comment: "test-rsa-1024@example.com",
    sha256: "SHA256:IRT5ICDH4oFteEaoS3ZZu50zNufZfHhugDNW0L+Re6E",
    md5: "bc:7a:25:8a:c5:8c:08:08:10:62:85:36:03:e7:86:1a",
};

const DSA_1024: Made = Made {
    line: "ssh-dss AAAAB3NzaC1kc3MAAACBAJ4ZbcO9fg4tdZl4KTm9sDdLOxiCVvx/xPD8Dd+AzPNuPN35/HRDOMMwzT8ilysj639S84RXgxpPDyhPljDhIdkkcnv4ulfGFN0hitViAEJE8GjnE40qUpkgSSQKjS50bbU/mqFoP1G2B9udDvPaRi1+j4ZU5hk77KqE8yMtRJTBAAAAFQDrWauJazV9lpNi8i6q6TaKpOFvjQAAAIAOkKjD/wxfRlRrvqXmDbnoMv5m5iMsSInzUBqwFAjDcHiHyL1neI7xKZZh+rzyf/kyVyT5GC8/lIrOF+HHKsew5UyypDS7M/rf0tlyaTFiDi3SKAbGBX+oyfn6eJIdIkpz7TQZXUQMkPfNgxLM9COjM43oXkH1Y1dowp9FtlWcGAAAAIA1CWbFNHvYrWGjumL/Jm7+Q7OTv4rLBEkj0OyIvtsqnU+ep79ih/tztB7mTxcIBEAaXzl3/6FaIIdvcMfmZZACa0EVPh5JqXQ7ei1GAG935zCuoroonz+gP+NftSHYwLjODC99Yf9L5rfjnZ+9pXDgTRu9DVffgEtZ/fD8Xs0IBA== test-dsa-1024@example.com",
    key_type: "ssh-dss",
    bits: 1024,
    comment: "test-dsa-1024@example.com",
    sha256: "SHA256:/TRxsAtlgLMNV6mnsFghcVA4C2Yx2g9EcKXRR4Nt1b0",
    md5: "65:56:14:b7:90:d7:9b:bf:62:d2:68:e2:c7:43:c8:d5",
};

const ECDSA_256: Made = Made {
    line: "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBLmFJAKRrHHzVn65goZIVnDJonvGS9jXOXmAVpD9d98jU4WtbD+sYsQBtaydE/XEtOXcTkIld4wC2wHY9yRcnZ8= test-ecdsa-256@example.com",
    key_type: "ecdsa-sha2-nistp256",
    bits: 256,
    comment: "test-ecdsa-256@example.com",
    sha256: "SHA256:jkErVtjyHUcJKIc7N7MEgGCEoXpvJeM7OM4nHX6kzdE",
    md5: "6f:b0:88:c8:01:14:20:e8:43:1a:5a:e9:f8:fe:51:c3",
};

const ECDSA_384: Made = Made {
    line: "ecdsa-sha2-nistp384 AAAAE2VjZHNhLXNoYTItbmlzdHAzODQAAAAIbmlzdHAzODQAAABhBBfT7RxnOeVWZgL/rW7zM0rKiPWB42stxOR/4rs/AXLjgeSTftopH+TBeErVZQO98Sc0+MYvMWW3eMPsqDV1gzc0EfkwOPoGl/IiVX4Ac4peXkYE8D5ysamXyXPrVtdA1w== test-ecdsa-384@example.com",
    key_type: "ecdsa-sha2-nistp384",
    bits: 384,
    comment: "test-ecdsa-384@example.com",
    sha256: "SHA256:54yJ8NtOwsliX64ObFsqg51TIZhQbi4HOdBq3Zk1s8w",
    md5: "3a:bd:94:20:48:e0:ec:fd:45:6c:4c:e2:3c:d1:a2:a8",
};

const ECDSA_521: Made = Made {
    line: "ecdsa-sha2-nistp521 AAAAE2VjZHNhLXNoYTItbmlzdHA1MjEAAAAIbmlzdHA1MjEAAACFBAB4HtNC1OKEdXS0hKy3XHd/7Hh9z1F/gmN7+MIinjRWUeBNNec4vcI0aR//a3zMxOGDBxOBOrzpqxiNg++08DxOdwBjO9LmK2FWL874icLWtoN6U2/J8j6KfzNLrtZCq8eKnrUrH+PHRErlyeF020igeWCDL+/ffrxBGfLS32ywO4NW8Q== test-ecdsa-521@example.com",
    key_type: "ecdsa-sha2-nistp521",
    bits: 521,
    comment: "test-ecdsa-521@example.com",
    sha256: "SHA256:sAmOMBHFNzcpCVCjAgpT2DrtqgX1BvrotqJerX64QkM",
    md5: "87:40:bf:87:4c:cb:09:37:2a:55:c5:b8:51:85:d5:5c",
};

const ED25519: Made = Made {
    line: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGNYEF4ATeEO2h7buwqVR/lHaSJj7zuUe3tPkH6PyN3z test-ed25519-256@example.com",
    key_type: "ssh-ed25519",
    bits: 256,
    comment: "test-ed25519-256@example.com",
    sha256: "SHA256:iADrBizlu30GOZ0TNgo7XrQW2MCjBB4Q3zATDHLGwtQ",
    md5: "6b:d9:3e:76:2b:e9:cc:03:c3:b1:0d:d1:59:f5:41:8b",
};

/// The two keys of `main`'s journeys (`e2e/ssh-key-fingerprint.spec.ts`), whose fingerprints `main`'s spec holds.
const JOURNEY_RSA: &str = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQDPZtM8NaxkAVu6E2lXUpBoqgWh24W0WNULU3r0fVOtpg8apbZPE/GkbAayJl9V31R2Y2aD1QKa+6rjOYSpoloJfEDoIBwoFWtBT8UybD873ji5jKXP0WZ2Fb6SEZRNu6wirWAA7Abhox5I38yYJ3hk9m6/9t/5GB8/AHkpsZ09Wow7UbId8NWkhZa+PYpNM6rCp9fZixFAX+fzjT6KCeei5SD6bH0pq0xvfWmkab6kIyrqLS2kiZpSm9s7O5jlbdHxgkU/SqHquyl8MSXSosnSPBbpYmIIKyG3pJr8PzzzAO9WQ9MSRx3MBGQVnvsN78zRD11sA3Rn5OuOZrZdt6et test-rsa@example.com";

const MADE: [Made; 6] = [RSA_1024, DSA_1024, ECDSA_256, ECDSA_384, ECDSA_521, ED25519];

fn read_key(source: &str) -> SshKeyInfo {
    analyze(source).unwrap_or_else(|failure| panic!("{source:?}: {failure}"))
}

fn refused(source: &str) -> Failure {
    analyze(source).expect_err(source)
}

/// A string of the wire format: its length in four bytes, then its bytes.
fn string(bytes: &[u8]) -> Vec<u8> {
    let length = u32::try_from(bytes.len()).unwrap();
    [&length.to_be_bytes()[..], bytes].concat()
}

/// The line of a key type over a blob of pieces.
fn line_of(key_type: &str, pieces: &[&[u8]]) -> String {
    let blob: Vec<u8> = pieces.iter().flat_map(|piece| string(piece)).collect();
    format!("{key_type} {} c", btoa(&blob))
}

#[test]
fn each_key_of_ssh_keygen_reads_as_ssh_keygen_reads_it() {
    for made in MADE {
        let info = read_key(made.line);
        assert_eq!(info.key_type, made.key_type, "{}", made.line);
        assert_eq!(info.bits, made.bits, "{}", made.line);
        assert_eq!(info.comment, made.comment, "{}", made.line);
        assert_eq!(info.sha256, made.sha256, "{}", made.line);
        assert_eq!(info.md5, made.md5, "{}", made.line);
    }
}

#[test]
fn the_journeys_key_has_the_fingerprints_the_journey_holds() {
    let info = read_key(JOURNEY_RSA);
    assert_eq!(info.bits, 2048);
    assert_eq!(info.comment, "test-rsa@example.com");
    assert_eq!(
        info.sha256,
        "SHA256:pERfJJCOe2869DlOwj6aMlgkqnFuTf77U88HfbZgz9A"
    );
    assert_eq!(info.md5, "0f:34:5f:24:06:6b:21:50:aa:20:17:65:d7:f3:e8:9c");
}

#[test]
fn a_key_without_a_comment_has_an_empty_one() {
    let line = ED25519
        .line
        .split(' ')
        .take(2)
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(read_key(&line).comment, "");
}

#[test]
fn options_before_the_type_are_one_word_and_are_dropped() {
    let line = format!("no-pty {}", ED25519.line);
    assert_eq!(read_key(&line).comment, ED25519.comment);
    // `from="a b"` is two words, so the type is the third and is not looked for.
    let spaced = format!("from=\"a b\" {}", ED25519.line);
    assert_eq!(refused(&spaced), Failure::Unrecognised);
    // The type first wins: what follows it is the blob, whatever it says.
    assert_eq!(
        refused(&format!("ssh-rsa {}", ED25519.line)),
        Failure::Unrecognised
    );
}

#[test]
fn more_lines_are_more_words_of_the_comment() {
    let line = format!("{}\n{}\n", ED25519.line, RSA_1024.line);
    let comment = read_key(&line).comment;
    assert_eq!(comment, format!("{} {}", ED25519.comment, RSA_1024.line));
    let spaced = format!(
        "ssh-ed25519\t{}\u{3000}a  \u{a0}\n b",
        ED25519.line.split(' ').nth(1).unwrap()
    );
    assert_eq!(read_key(&spaced).comment, "a b");
}

#[test]
fn a_comment_or_a_blank_is_no_key() {
    for source in [
        "",
        "   ",
        "\n",
        "# ",
        &format!("#{}", ED25519.line),
        &format!("# c\n{}", ED25519.line),
    ] {
        assert_eq!(refused(source), Failure::Unrecognised, "{source:?}");
    }
}

#[test]
fn words_that_are_not_a_type_then_a_blob_are_no_key() {
    let blob = ED25519.line.split(' ').nth(1).unwrap();
    for source in [
        "ssh-rsa",
        "ssh-rsa AAAA",
        "a ssh-rsa",
        "not a valid key",
        "SSH-ED25519 x",
        &format!("ssh-ed25519{blob}"),
        &format!("{blob} ssh-ed25519"),
    ] {
        assert_eq!(refused(source), Failure::Unrecognised, "{source:?}");
    }
}

#[test]
fn a_blob_that_is_not_base64_is_no_key() {
    let blob = ED25519.line.split(' ').nth(1).unwrap();
    let bare = blob.trim_end_matches('=');
    for text in [
        "!!!invalid-base64!!!".to_owned(),
        bare.replace('+', "-").replace('/', "_"),
        format!(
            "{}é{}",
            bare.chars().take(5).collect::<String>(),
            bare.chars().skip(6).collect::<String>()
        ),
        format!("{bare}A"),
        format!("{bare}===="),
        format!("={bare}"),
    ] {
        assert_eq!(
            refused(&format!("ssh-ed25519 {text} c")),
            Failure::Unrecognised,
            "{text}"
        );
    }
    // Padding is not asked for: the blob of 51 bytes is 68 characters with it, 68 without.
    assert!(analyze(&format!("ssh-ed25519 {bare} c")).is_ok());
}

#[test]
fn a_private_key_is_refused_before_anything_else() {
    for source in [
        "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA...\n-----END RSA PRIVATE KEY-----",
        "-----BEGIN OPENSSH PRIVATE KEY-----",
        "-----BEGIN-----PRIVATE KEY-----",
        &format!("{}\n-----BEGIN PRIVATE KEY-----", ED25519.line),
        &format!("{} -----BEGIN PRIVATE KEY-----", ED25519.line),
    ] {
        assert_eq!(refused(source), Failure::PrivateKey, "{source:?}");
    }
    // `.` stops at a line end, so the two must share a line.
    for end in ["\n", "\r", "\u{2028}", "\u{2029}"] {
        let source = format!("-----BEGIN{end}PRIVATE KEY-----");
        assert_eq!(refused(&source), Failure::Unrecognised, "{source:?}");
    }
    // The first word that follows BEGIN is no matter, the order is.
    assert_eq!(
        refused("PRIVATE KEY----- -----BEGIN"),
        Failure::Unrecognised
    );
    assert_eq!(refused("-----BEGIN PRIVATE KEY---"), Failure::Unrecognised);
}

#[test]
fn what_is_said_of_each_failure_is_what_main_says() {
    assert_eq!(
        Failure::TooLarge.to_string(),
        "Input too large. SSH public keys are typically under 1 KB."
    );
    assert_eq!(
        Failure::PrivateKey.to_string(),
        "This appears to be a private key. Only paste public keys for security."
    );
    assert_eq!(
        Failure::Unrecognised.to_string(),
        "SSH key format not recognized (e.g., ssh-rsa AAAA... user@host)"
    );
}
