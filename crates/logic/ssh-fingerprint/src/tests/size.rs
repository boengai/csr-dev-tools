//! The limit on what is read, in the UTF-16 units JavaScript counts, and the work a source
//! of any size costs.

use super::*;

/// A key line padded with `filler` to exactly `units` UTF-16 units.
fn padded(units: usize, filler: &str) -> String {
    let head = format!("{} ", ED25519.line);
    let width = filler.encode_utf16().count();
    let fillers = (units - head.encode_utf16().count()) / width;
    format!("{head}{}", filler.repeat(fillers))
}

#[test]
fn a_source_of_16384_units_is_read_and_one_more_is_too_large() {
    assert_eq!(read_key(&padded(16_384, "x")).key_type, "ssh-ed25519");
    assert_eq!(refused(&padded(16_385, "x")), Failure::TooLarge);
    assert_eq!(refused(&padded(16_386, "x")), Failure::TooLarge);
}

#[test]
fn a_unit_of_two_code_units_counts_twice() {
    let source = padded(16_384, "🔑");
    assert!(source.encode_utf16().count() <= 16_384);
    assert!(analyze(&source).is_ok());
    let over = format!("{source}x🔑");
    assert!(over.encode_utf16().count() > 16_384);
    assert_eq!(refused(&over), Failure::TooLarge);
    // 8,193 of them are 16,386 units, though only 8,193 characters.
    let wide = format!("{} {}", ED25519.line, "🔑".repeat(8_192));
    assert_eq!(refused(&wide), Failure::TooLarge);
}

#[test]
fn the_limit_is_over_the_trimmed_source() {
    let spaced = format!(
        "{}{}{}",
        " ".repeat(10_000),
        padded(16_384, "x"),
        "\n".repeat(10_000)
    );
    assert!(analyze(&spaced).is_ok());
}

#[test]
fn a_source_far_over_the_limit_is_answered_as_too_large() {
    for source in [
        format!("ssh-rsa {}", "A".repeat(5_000_000)),
        "-----BEGIN ".repeat(300_000),
        "ssh-rsa AAAA ".repeat(300_000),
        "\n".repeat(3_000_000).replace('\n', "x\n"),
    ] {
        assert_eq!(refused(&source), Failure::TooLarge);
    }
}

#[test]
fn a_private_key_over_the_limit_is_too_large_first() {
    let source = format!("-----BEGIN PRIVATE KEY-----{}", "x".repeat(20_000));
    assert_eq!(refused(&source), Failure::TooLarge);
}
