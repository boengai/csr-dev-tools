//! What `main`'s `src/utils/bcrypt-hasher.ts` and its spec know of a hash.

use super::super::hashing::*;
use super::HASH;

#[test]
fn the_costs_are_4_to_16_with_main_hints_on_five() {
    let options = cost_options();
    let values: Vec<_> = options.iter().map(|option| option.value.as_str()).collect();
    assert_eq!(
        values,
        [
            "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16"
        ]
    );
    let labelled: Vec<_> = options
        .iter()
        .filter(|option| option.value != option.label)
        .map(|option| option.label.as_str())
        .collect();
    assert_eq!(
        labelled,
        [
            "4 (fast)",
            "10 (default)",
            "12 (~300ms)",
            "14 (~1s)",
            "16 (~4s)"
        ]
    );
}

#[test]
fn a_password_is_cut_after_72_bytes_not_characters() {
    assert!(!is_truncated(&"a".repeat(72)));
    assert!(is_truncated(&"a".repeat(73)));
    // 37 two-byte characters are 74 bytes.
    assert!(is_truncated(&"é".repeat(37)));
    assert!(!is_truncated(&"é".repeat(36)));
    assert!(!is_truncated(""));
    // An emoji is four bytes: 18 are 72, and one more is over.
    assert!(!is_truncated(&"😀".repeat(18)));
    assert!(is_truncated(&"😀".repeat(19)));
}

#[test]
fn the_notices_are_the_truncation_then_the_cost() {
    assert_eq!(notices("short", 12), Vec::<String>::new());
    assert_eq!(
        notices(&"a".repeat(73), 10),
        ["Password exceeds 72 bytes — bcrypt will truncate to first 72 bytes"]
    );
    assert_eq!(
        notices("short", 13),
        [
            "Cost 13 is slow — each step doubles the hashing time and blocks a CPU core until it finishes."
        ]
    );
    let both = notices(&"a".repeat(73), 16);
    assert_eq!(both.len(), 2);
    assert!(both[0].starts_with("Password exceeds"));
    assert!(both[1].starts_with("Cost 16 is slow"));
}

#[test]
fn a_hash_is_a_version_a_cost_of_04_to_31_and_53_characters() {
    assert!(is_valid_hash(HASH));
    for version in ["2a", "2b", "2y"] {
        assert!(is_valid_hash(&format!("${version}$10${}", "a".repeat(53))));
    }
    assert!(!is_valid_hash(
        "$2x$10$aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    ));
    assert!(!is_valid_hash("not-a-valid-hash"));
    assert!(!is_valid_hash(""));
}

#[test]
fn the_cost_in_a_hash_runs_from_04_to_31() {
    let with = |cost: &str| format!("$2b${cost}${}", "a".repeat(53));
    for cost in ["04", "09", "10", "29", "30", "31"] {
        assert!(is_valid_hash(&with(cost)), "{cost}");
    }
    for cost in ["00", "03", "32", "99", "+4", "4 ", "1a", "-1"] {
        assert!(!is_valid_hash(&with(cost)), "{cost}");
    }
}

#[test]
fn a_hash_is_60_units_not_more_not_fewer() {
    let tail = "a".repeat(53);
    assert!(is_valid_hash(&format!("$2b$10${tail}")));
    assert!(!is_valid_hash(&format!("$2b$10${tail}a")));
    let short: String = tail.chars().skip(1).collect();
    assert!(!is_valid_hash(&format!("$2b$10${short}")));
    assert!(!is_valid_hash(&format!(" $2b$10${tail}")));
}

#[test]
fn a_character_is_a_utf_16_unit_and_not_a_line_terminator() {
    let head = "$2b$10$";
    // 53 units: a pair of surrogates counts for two.
    assert!(is_valid_hash(&format!("{head}😀{}", "a".repeat(51))));
    assert!(!is_valid_hash(&format!("{head}😀{}", "a".repeat(52))));
    assert!(is_valid_hash(&format!("{head}é{}", "a".repeat(52))));
    for terminator in ['\n', '\r', '\u{2028}', '\u{2029}'] {
        let hash = format!("{head}{terminator}{}", "a".repeat(52));
        assert!(!is_valid_hash(&hash), "{terminator:?}");
    }
    // Other spaces are characters.
    assert!(is_valid_hash(&format!("{head}\t {}", "a".repeat(51))));
}

#[test]
fn a_hash_has_a_version_a_cost_and_a_salt() {
    let parts = breakdown(HASH).unwrap();
    assert_eq!(parts.version, "2b");
    assert_eq!(parts.rounds, 10);
    assert_eq!(parts.salt, "xOQ2fOG3VOOh7LJ5KpoI8e");
    assert_eq!(breakdown("short"), None);
}

#[test]
fn a_cost_above_16_is_too_slow_to_run() {
    let with = |cost: &str| format!("$2b${cost}${}", "a".repeat(53));
    assert_eq!(check_hash(&with("16")), Ok(()));
    assert_eq!(
        check_hash(&with("17")),
        Err("Cost 17 is too slow to run in the browser. Maximum supported cost is 16.".to_owned())
    );
    assert_eq!(check_hash(&with("31")), Err(too_slow(31)));
}

#[test]
fn a_string_that_is_not_a_hash_is_the_invalid_hash_message() {
    let expected = "Invalid bcrypt hash. Expected format: $2a$/$2b$/$2y$ followed by cost and 53 characters (e.g., $2b$10$...)";
    assert_eq!(check_hash("not-a-valid-hash"), Err(expected.to_owned()));
    // The shape is judged before the cost: a cost over 31 is not a hash.
    assert_eq!(
        check_hash(&format!("$2b$40${}", "a".repeat(53))),
        Err(expected.to_owned())
    );
}
