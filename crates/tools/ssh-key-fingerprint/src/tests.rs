//! The SSH Key Fingerprint against `main`'s journeys (`e2e/ssh-key-fingerprint.spec.ts`) and
//! the rows `main` draws; the readings of keys are the logic crate's tests.

use super::*;

mod javascript;

const ED25519: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGwOFE3jdXhaTQ2iNwU52q9E9yO1HV35G3BXiLyTuNdY test-ed25519@example.com";

fn labelled(source: &str) -> Vec<(String, String, bool)> {
    key_rows(source)
        .unwrap_or_else(|error| panic!("{error}"))
        .into_iter()
        .map(|row| (row.label, row.value, row.copy))
        .collect()
}

#[test]
fn a_key_has_a_row_for_each_thing_main_shows() {
    assert_eq!(
        labelled(ED25519),
        [
            ("Key Type", "ssh-ed25519", true),
            ("Bit Size", "256", true),
            ("Comment", "test-ed25519@example.com", true),
            (
                "SHA256",
                "SHA256:Kxyvd3F2U3kIp3JOSsiKwN38RBXo5Osm8qUh15q5jYs",
                true
            ),
            (
                "MD5 (legacy)",
                "86:d9:ae:20:a9:24:04:8a:52:08:3d:84:0b:04:7e:53",
                true
            ),
        ]
        .map(|(label, value, copy)| (label.to_owned(), value.to_owned(), copy))
    );
}

/// `main`'s journeys press each Copy and look for the toast, not the clipboard: the Copy of
/// each row takes what the row shows.
#[test]
fn each_copy_takes_the_value_its_row_shows() {
    let rows = key_rows(ED25519).unwrap();
    assert_eq!(rows.len(), 5);
    for row in &rows {
        assert!(row.copy, "{}", row.label);
        assert_eq!(row.copied(), row.value, "{}", row.label);
    }
    assert_eq!(
        rows[3].copied(),
        "SHA256:Kxyvd3F2U3kIp3JOSsiKwN38RBXo5Osm8qUh15q5jYs"
    );
    assert_eq!(
        rows[4].copied(),
        "86:d9:ae:20:a9:24:04:8a:52:08:3d:84:0b:04:7e:53"
    );
}

#[test]
fn a_key_with_no_comment_says_none_and_has_nothing_to_copy() {
    let bare: Vec<&str> = ED25519.split(' ').take(2).collect();
    let rows = labelled(&bare.join(" "));
    assert_eq!(rows[2], ("Comment".to_owned(), "(none)".to_owned(), false));
    assert_eq!(rows.iter().filter(|row| row.2).count(), 4);
}

#[test]
fn what_main_says_of_text_that_is_no_key_is_said() {
    assert_eq!(
        key_rows("not a valid key").unwrap_err(),
        "SSH key format not recognized (e.g., ssh-rsa AAAA... user@host)"
    );
    assert_eq!(
        key_rows(
            "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA...\n-----END RSA PRIVATE KEY-----"
        )
        .unwrap_err(),
        "This appears to be a private key. Only paste public keys for security."
    );
    assert_eq!(
        key_rows(&format!("ssh-rsa {}", "A".repeat(16_385))).unwrap_err(),
        "Input too large. SSH public keys are typically under 1 KB."
    );
}

#[test]
fn a_comment_is_shown_as_text() {
    let source = format!("{ED25519} <img src=x onerror=alert(1)>");
    let rows = labelled(&source);
    assert_eq!(
        rows[2].1,
        "test-ed25519@example.com <img src=x onerror=alert(1)>"
    );
}
