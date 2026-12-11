//! What the Tool knows of a bcrypt hash and of the costs it runs, as `main`'s
//! `src/utils/bcrypt-hasher.ts`: no browser type is in here.

use ui::primitives::select::SelectOption;

/// The lowest cost bcrypt takes, and the first in the list.
pub(crate) const MIN_COST: u32 = 4;
/// The highest cost the Tool runs: each step doubles the work, 16 takes about
/// four seconds, and 31 would take hours.
pub(crate) const MAX_COST: u32 = 16;
/// Costs above this get a "this will be slow" notice.
pub(crate) const SLOW_COST: u32 = 12;
pub(crate) const DEFAULT_COST: u32 = 10;

/// The longest password bcrypt reads, in bytes.
const LONGEST_PASSWORD: usize = 72;
/// How long a hash is: the characters of a hash are ASCII, so bytes and
/// UTF-16 units are the same count.
const HASH_LENGTH: usize = 60;
/// The characters after the cost: 22 of salt, then 31 of hash.
const TAIL_LENGTH: usize = 53;
/// Where the last salt character is in the tail, and the last hash character.
const SALT_LAST: usize = 21;
const HASH_LAST: usize = 52;
/// The last salt character holds 4 spare bits, and the last hash character 2.
/// Every encoder writes them as zero, and the worker re-encodes and compares
/// whole strings, so no other last character can verify (#858).
const SALT_LAST_CHARACTERS: &[u8] = b".Oeu";
const HASH_LAST_CHARACTERS: &[u8] = b".CGKOSWaeimquy26";

pub(crate) const INVALID_HASH: &str = "Invalid bcrypt hash. Expected format: $2a$/$2b$/$2y$ followed by cost and 53 characters (e.g., $2b$10$...)";
pub(crate) const HASH_FAILED: &str = "Hashing failed. Please try again.";
pub(crate) const VERIFY_FAILED: &str = "Verification failed. Please check inputs.";

/// What `main` says of a cost above the highest it runs.
pub(crate) fn too_slow(cost: u32) -> String {
    format!("Cost {cost} is too slow to run in the browser. Maximum supported cost is {MAX_COST}.")
}

/// The costs 4 to 16, with `main`'s hints on the five it gives one.
pub(crate) fn cost_options() -> Vec<SelectOption> {
    (MIN_COST..=MAX_COST)
        .map(|cost| {
            let label = match cost {
                4 => "4 (fast)".to_owned(),
                10 => "10 (default)".to_owned(),
                12 => "12 (~300ms)".to_owned(),
                14 => "14 (~1s)".to_owned(),
                16 => "16 (~4s)".to_owned(),
                other => other.to_string(),
            };
            SelectOption::new(cost.to_string(), label)
        })
        .collect()
}

/// Whether bcrypt will leave part of `password` out: it reads 72 bytes.
pub(crate) fn is_truncated(password: &str) -> bool {
    password.len() > LONGEST_PASSWORD
}

/// What the Hash tab says is valid, but: the truncation first, then the cost.
pub(crate) fn notices(password: &str, cost: u32) -> Vec<String> {
    let mut notices = Vec::new();
    if is_truncated(password) {
        notices
            .push("Password exceeds 72 bytes — bcrypt will truncate to first 72 bytes".to_owned());
    }
    if cost > SLOW_COST {
        notices.push(format!(
            "Cost {cost} is slow — each step doubles the hashing time and blocks a CPU core until it finishes."
        ));
    }
    notices
}

/// Whether `input` is what `main`'s `isValidBcryptHash` takes since #858:
/// `$2a$`, `$2b$` or `$2y$`, a cost of 04 to 31, `$`, and 53 characters of
/// bcrypt's alphabet `./A-Za-z0-9`, the last of the salt one of `.Oeu` and the
/// last of the hash one of `.CGKOSWaeimquy26`: 60 in all. Nothing else is run:
/// a tail of 53 `a` would cost a full hashing and can only come to `false`.
pub(crate) fn is_valid_hash(input: &str) -> bool {
    if input.len() != HASH_LENGTH {
        return false;
    }
    let (Some(cost), Some(tail)) = (cost_of(input), input.as_bytes().get(7..)) else {
        return false;
    };
    tail.len() == TAIL_LENGTH
        && (4..=31).contains(&cost)
        && tail.iter().all(|&byte| is_alphabet(byte))
        && tail
            .get(SALT_LAST)
            .is_some_and(|last| SALT_LAST_CHARACTERS.contains(last))
        && tail
            .get(HASH_LAST)
            .is_some_and(|last| HASH_LAST_CHARACTERS.contains(last))
}

/// A character of bcrypt's base-64: `.`, `/`, a letter or a digit.
fn is_alphabet(byte: u8) -> bool {
    byte == b'.' || byte == b'/' || byte.is_ascii_alphanumeric()
}

/// The two digits of the cost, of a hash that begins `$2a$`, `$2b$` or `$2y$`.
/// The hash is not judged any further.
fn cost_of(hash: &str) -> Option<u32> {
    let [
        b'$',
        b'2',
        b'a' | b'b' | b'y',
        b'$',
        tens @ b'0'..=b'9',
        ones @ b'0'..=b'9',
        b'$',
        ..,
    ] = hash.as_bytes()
    else {
        return None;
    };
    Some(u32::from(tens - b'0') * 10 + u32::from(ones - b'0'))
}

/// The parts of a bcrypt hash that `main`'s breakdown shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Breakdown {
    pub(crate) version: String,
    pub(crate) rounds: u32,
    pub(crate) salt: String,
}

/// `main`'s `parseBcryptHash`: the version, the cost and the 22-character salt.
/// A hash the worker made is read; a string that is not one has no breakdown.
pub(crate) fn breakdown(hash: &str) -> Option<Breakdown> {
    Some(Breakdown {
        version: hash.get(1..3)?.to_owned(),
        rounds: cost_of(hash)?,
        salt: hash.get(7..29)?.to_owned(),
    })
}

/// What stands between a valid hash and the worker: a cost above the highest
/// the Tool runs.
pub(crate) fn check_cost(hash: &str) -> Result<(), String> {
    match cost_of(hash) {
        Some(cost) if cost > MAX_COST => Err(too_slow(cost)),
        _ => Ok(()),
    }
}

/// What the Verify tab says of a hash before it runs anything.
pub(crate) fn check_hash(hash: &str) -> Result<(), String> {
    if !is_valid_hash(hash) {
        return Err(INVALID_HASH.to_owned());
    }
    check_cost(hash)
}
