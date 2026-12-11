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

/// The 53 characters after the cost of a hash the worker made.
fn tail() -> &'static str {
    HASH.get(7..).unwrap()
}

#[test]
fn a_hash_is_a_version_a_cost_of_04_to_31_and_53_characters() {
    assert!(is_valid_hash(HASH));
    for version in ["2a", "2b", "2y"] {
        assert!(is_valid_hash(&format!("${version}$10${}", tail())));
    }
    assert!(!is_valid_hash(&format!("$2x$10${}", tail())));
    assert!(!is_valid_hash("not-a-valid-hash"));
    assert!(!is_valid_hash(""));
}

#[test]
fn the_cost_in_a_hash_runs_from_04_to_31() {
    let with = |cost: &str| format!("$2b${cost}${}", tail());
    for cost in ["04", "09", "10", "29", "30", "31"] {
        assert!(is_valid_hash(&with(cost)), "{cost}");
    }
    for cost in ["00", "03", "32", "99", "+4", "4 ", "1a", "-1"] {
        assert!(!is_valid_hash(&with(cost)), "{cost}");
    }
}

#[test]
fn a_hash_is_60_units_not_more_not_fewer() {
    assert!(is_valid_hash(&format!("$2b$10${}", tail())));
    assert!(!is_valid_hash(&format!("$2b$10${}a", tail())));
    assert!(!is_valid_hash(&format!(
        "$2b$10${}",
        tail().get(1..).unwrap()
    )));
    assert!(!is_valid_hash(&format!(" $2b$10${}", tail())));
}

/// Everything after the cost is bcrypt's alphabet, `./A-Za-z0-9` (#858): a
/// letter outside it, a space, a line break or a character outside ASCII is
/// no hash, where `main` took any 53 characters and ran the hashing.
#[test]
fn a_character_outside_the_alphabet_is_not_a_hash() {
    let bad = [
        '!', '-', '_', ' ', '+', '=', '$', 'é', '\n', '\r', '\t', '\u{2028}', '😀',
    ];
    // First, last and spare-bit places of the salt and of the hash.
    for place in [7, 20, 28, 29, 45, 59] {
        for character in bad {
            let mut hash: Vec<char> = HASH.chars().collect();
            hash[place] = character;
            let hash: String = hash.into_iter().collect();
            assert!(!is_valid_hash(&hash), "{character:?} at {place}");
        }
    }
}

/// 22 salt characters hold 132 bits for a 128-bit salt, and 31 hash characters
/// hold 186 for 184: the last of each has spare bits, which every encoder
/// writes as zero. The worker re-encodes and compares whole strings, so a hash
/// with another last character can never verify (#858).
#[test]
fn only_the_last_characters_an_encoder_writes_are_accepted() {
    const ALPHABET: &str = "./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let accepted = |place: usize| -> String {
        ALPHABET
            .chars()
            .filter(|character| {
                let mut hash: Vec<char> = HASH.chars().collect();
                hash[place] = *character;
                is_valid_hash(&hash.into_iter().collect::<String>())
            })
            .collect()
    };
    assert_eq!(accepted(28), ".Oeu");
    assert_eq!(accepted(59), ".CGKOSWaeimquy26");
    // Any other place takes the whole alphabet.
    assert_eq!(accepted(27), ALPHABET);
    assert_eq!(accepted(58), ALPHABET);
    assert_eq!(accepted(7), ALPHABET);
}

/// Nothing that verifies today is refused: the hash is the worker's own, so a
/// refused last character is one `verify` re-encodes to another and compares
/// unequal. Every character of the alphabet, in both places, against the real
/// hashing at the lowest cost.
#[test]
fn a_hash_that_is_refused_never_verifies() {
    const ALPHABET: &str = "./ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let cost = logic_bcrypt::Cost::new(4).unwrap();
    let hash = logic_bcrypt::hash_password(b"pw", cost, &[3; 16]);
    assert!(is_valid_hash(&hash) && logic_bcrypt::verify_password(b"pw", &hash));
    for place in [28, 59] {
        for character in ALPHABET.chars() {
            let mut variant: Vec<char> = hash.chars().collect();
            variant[place] = character;
            let variant: String = variant.into_iter().collect();
            if !is_valid_hash(&variant) {
                assert!(
                    !logic_bcrypt::verify_password(b"pw", &variant),
                    "{character} at {place}"
                );
            }
        }
    }
}

/// The issue's example: 53 `a` after the cost is inside the alphabet and still
/// no hash, so cost 16 is not run for it, and the Tool says what it says of any
/// string that is not one.
#[test]
fn a_run_of_a_is_refused_before_any_hashing() {
    let junk = format!("$2b$16${}", "a".repeat(53));
    assert!(!is_valid_hash(&junk));
    assert_eq!(check_hash(&junk), Err(INVALID_HASH.to_owned()));
    // And a junk tail is refused ahead of a cost that is too high.
    assert_eq!(
        check_hash(&format!("$2b$31${}", "a".repeat(53))),
        Err(INVALID_HASH.to_owned())
    );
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
    let with = |cost: &str| format!("$2b${cost}${}", tail());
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
        check_hash(&format!("$2b$40${}", tail())),
        Err(expected.to_owned())
    );
}
