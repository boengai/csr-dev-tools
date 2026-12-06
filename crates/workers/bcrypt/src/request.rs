//! The worker's two requests and their answers, as bytes in and text out. No
//! browser type is in here, so the native tests run all of it.
//!
//! A request is bytes, the first of which says what it asks:
//!
//! | Request | Bytes |
//! |---|---|
//! | hash | `[HASH, cost, salt (16 bytes), password…]` |
//! | verify | `[VERIFY, hash length (2 bytes, little-endian), hash…, password…]` |
//!
//! The password is whatever follows the header, to the end: its bytes are
//! UTF-8 from a Rust `String`, and bcrypt reads at most 72 of them. A verify's
//! hash has its length in front, so whatever the user typed in the hash field,
//! a zero byte included, can be sent as it is and refused here, and never
//! reads as part of the password. A hash of 65,536 bytes or more cannot be
//! sent, and is no hash: the caller refuses it first. The salt is the caller's, 16 random bytes: this crate takes no random
//! source (ADR-0035 §2).
//!
//! The answer is text: the 60-character hash, or `true` or `false` for a verify.
//! A refusal is the text the Tool shows, as `main`'s are.

use logic_bcrypt::{Cost, hash_password, verify_password};

/// The first byte of a hash request.
pub(crate) const HASH: u8 = 1;
/// The first byte of a verify request.
pub(crate) const VERIFY: u8 = 2;

/// The highest cost the worker runs, as `main`'s `BCRYPT_MAX_COST`: each step
/// doubles the work, cost 16 takes about four seconds, and 31, which bcrypt
/// allows, would pin a core for hours. The Tool's cost list ends here too.
const MAX_COST: u32 = 16;
/// How long a bcrypt hash is.
const HASH_LENGTH: usize = 60;
const SALT_LENGTH: usize = 16;

/// What `main` says of a hash that is not one, whatever its cost.
const INVALID_HASH: &str = "Invalid bcrypt hash. Expected format: $2a$/$2b$/$2y$ followed by cost and 53 characters (e.g., $2b$10$...)";
/// A request that is none of the two shapes above: the caller's bug, not the user's input.
const MALFORMED: &str = "Malformed bcrypt request";

fn too_slow(cost: u32) -> String {
    format!("Cost {cost} is too slow to run in the browser. Maximum supported cost is {MAX_COST}.")
}

/// Answers `request`. `started` is called once, after the request has been
/// accepted and before the hashing, which is one run with nothing to report
/// part-way: it is the worker's only progress.
pub(crate) fn answer(request: &[u8], started: impl FnOnce()) -> Result<String, String> {
    match request.split_first() {
        Some((&HASH, rest)) => hash(rest, started),
        Some((&VERIFY, rest)) => verify(rest, started),
        _ => Err(MALFORMED.to_owned()),
    }
}

fn hash(rest: &[u8], started: impl FnOnce()) -> Result<String, String> {
    let Some((&rounds, rest)) = rest.split_first() else {
        return Err(MALFORMED.to_owned());
    };
    let Some((salt, password)) = rest.split_first_chunk::<SALT_LENGTH>() else {
        return Err(MALFORMED.to_owned());
    };
    let cost = cost_of(u32::from(rounds))?;
    started();
    Ok(hash_password(password, cost, salt))
}

/// The cost to hash at: one `logic-bcrypt` takes, and one the worker runs.
fn cost_of(rounds: u32) -> Result<Cost, String> {
    let cost = Cost::new(rounds).map_err(|refused| refused.to_string())?;
    if rounds > MAX_COST {
        return Err(too_slow(rounds));
    }
    Ok(cost)
}

fn verify(rest: &[u8], started: impl FnOnce()) -> Result<String, String> {
    let Some((length, rest)) = rest.split_first_chunk::<2>() else {
        return Err(MALFORMED.to_owned());
    };
    let Some((hash, password)) = rest.split_at_checked(usize::from(u16::from_le_bytes(*length)))
    else {
        return Err(MALFORMED.to_owned());
    };
    let hash = check_hash(hash)?;
    started();
    Ok(verify_password(password, hash).to_string())
}

/// `hash` as text, if it has the shape `main`'s Tool takes (`$2a$`, `$2b$` or
/// `$2y$`, a cost of 04 to 31, 60 bytes), and its cost is one the worker runs.
/// What follows the cost is for `logic-bcrypt`, which matches no password to a
/// tail that is not a salt and a digest.
///
/// `logic-bcrypt` reads a cost of `+4` or `00` to `03`, wraps one over 31 and has
/// no cap (#339), so the cost is read and judged here, before it is given.
fn check_hash(hash: &[u8]) -> Result<&str, String> {
    let invalid = || INVALID_HASH.to_owned();
    let [
        b'$',
        b'2',
        b'a' | b'b' | b'y',
        b'$',
        tens @ b'0'..=b'9',
        ones @ b'0'..=b'9',
        b'$',
        ..,
    ] = hash
    else {
        return Err(invalid());
    };
    let cost = u32::from(tens - b'0') * 10 + u32::from(ones - b'0');
    if hash.len() != HASH_LENGTH || !(4..=31).contains(&cost) {
        return Err(invalid());
    }
    if cost > MAX_COST {
        return Err(too_slow(cost));
    }
    std::str::from_utf8(hash).map_err(|_| invalid())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// A vector of Openwall's `crypt_blowfish`, as `logic-bcrypt`'s own tests have it: the salt
    /// of the hash, decoded by something that is not this crate.
    const SALT: [u8; 16] = [
        0x10, 0x41, 0x04, 0x10, 0x41, 0x04, 0x10, 0x41, 0x04, 0x10, 0x41, 0x04, 0x10, 0x41, 0x04,
        0x10,
    ];
    const HASH_OF_UXU: &str = "$2b$05$CCCCCCCCCCCCCCCCCCCCC.E5YPO9kmyuRGyh0XouQYb4YMJKvyOeW";

    fn hash_request(rounds: u8, salt: &[u8], password: &[u8]) -> Vec<u8> {
        [&[HASH, rounds][..], salt, password].concat()
    }

    fn verify_request(hash: &str, password: &[u8]) -> Vec<u8> {
        let length = u16::try_from(hash.len()).unwrap_or(u16::MAX).to_le_bytes();
        [&[VERIFY][..], &length, hash.as_bytes(), password].concat()
    }

    /// The answer, and how many times the worker reported that it started.
    fn run(request: &[u8]) -> (Result<String, String>, u32) {
        let started = Cell::new(0);
        let answer = answer(request, || started.set(started.get() + 1));
        (answer, started.get())
    }

    #[test]
    fn a_hash_request_answers_with_the_hash_of_its_salt_and_password() {
        let (answer, started) = run(&hash_request(5, &SALT, b"U*U"));
        assert_eq!(answer.as_deref(), Ok(HASH_OF_UXU));
        assert_eq!(started, 1);
    }

    #[test]
    fn a_verify_request_answers_whether_the_password_matches() {
        assert_eq!(
            run(&verify_request(HASH_OF_UXU, b"U*U")),
            (Ok("true".to_owned()), 1)
        );
        assert_eq!(
            run(&verify_request(HASH_OF_UXU, b"U*")),
            (Ok("false".to_owned()), 1)
        );
        // Whatever the tool that made the hash called the algorithm.
        let from_2a = HASH_OF_UXU.replacen("$2b$", "$2a$", 1);
        assert_eq!(
            run(&verify_request(&from_2a, b"U*U")).0.as_deref(),
            Ok("true")
        );
    }

    #[test]
    fn a_password_may_be_empty_and_hold_zero_bytes() {
        for password in [&b""[..], b"a\0b", b"\0"] {
            let (hash, _) = run(&hash_request(4, &SALT, password));
            let hash = hash.unwrap_or_default();
            assert_eq!(hash.len(), HASH_LENGTH, "{password:?}");
            assert_eq!(
                run(&verify_request(&hash, password)).0.as_deref(),
                Ok("true"),
                "{password:?}"
            );
        }
    }

    #[test]
    fn only_the_first_72_bytes_of_a_password_count() {
        let long = [b'x'; 80];
        let (hash, _) = run(&hash_request(4, &SALT, &long));
        let hash = hash.unwrap_or_default();
        assert_eq!(
            run(&verify_request(&hash, &long[..72])).0.as_deref(),
            Ok("true")
        );
        assert_eq!(
            run(&verify_request(&hash, &long[..71])).0.as_deref(),
            Ok("false")
        );
    }

    #[test]
    fn a_cost_outside_bcrypts_range_is_refused_with_main_s_message() {
        for rounds in [0, 3, 32, 255] {
            let (answer, started) = run(&hash_request(rounds, &SALT, b"x"));
            assert_eq!(
                answer.err().as_deref(),
                Some("Cost must be between 4 and 31"),
                "{rounds}"
            );
            assert_eq!(started, 0);
        }
    }

    #[test]
    fn a_cost_over_16_is_too_slow_to_run() {
        for rounds in [17, 20, 31] {
            let (answer, started) = run(&hash_request(rounds, &SALT, b"x"));
            assert_eq!(
                answer.err(),
                Some(format!(
                    "Cost {rounds} is too slow to run in the browser. Maximum supported cost is 16."
                ))
            );
            assert_eq!(started, 0);
        }
    }

    #[test]
    fn the_costs_from_4_to_16_are_the_ones_it_runs() {
        for rounds in 4..=16 {
            assert_eq!(cost_of(rounds).err(), None, "{rounds}");
        }
        assert_eq!(cost_of(17).err(), Some(too_slow(17)));
        assert!(cost_of(3).is_err());
    }

    #[test]
    fn a_verify_judges_the_cost_in_the_hash_before_it_hashes() {
        let tail = "A".repeat(53);
        let hash = |version: &str, cost: &str| format!("${version}${cost}${tail}");
        for cost in ["04", "10", "16"] {
            assert_eq!(
                check_hash(hash("2b", cost).as_bytes()).err(),
                None,
                "{cost}"
            );
        }
        assert_eq!(check_hash(hash("2y", "04").as_bytes()).err(), None);
        assert_eq!(check_hash(hash("2a", "04").as_bytes()).err(), None);
        for cost in ["17", "20", "31"] {
            let cost_number = cost.parse().unwrap_or_default();
            assert_eq!(
                check_hash(hash("2b", cost).as_bytes()).err(),
                Some(too_slow(cost_number))
            );
            assert_eq!(
                run(&verify_request(&hash("2b", cost), b"x")),
                (Err(too_slow(cost_number)), 0)
            );
        }
        // What `logic-bcrypt` would read as a cost, or wrap into one.
        for cost in [
            "00", "03", "32", "68", "+4", "-4", " 4", "4 ", "1x", "x1", "٤٤",
        ] {
            assert_eq!(
                check_hash(hash("2b", cost).as_bytes()).err().as_deref(),
                Some(INVALID_HASH),
                "{cost}"
            );
        }
    }

    #[test]
    fn a_verify_refuses_what_is_not_a_bcrypt_hash_without_hashing() {
        let tail = "A".repeat(53);
        let refused = [
            String::new(),
            "hello".to_owned(),
            format!("$2c$10${tail}"),
            format!("$3b$10${tail}"),
            format!("2b$10${tail}"),
            format!("$2b$10x{tail}"),
            format!("$2b$10${}", "A".repeat(52)),
            format!("$2b$10${tail}A"),
            format!("$2b$10${}", tail.replacen('A', "é", 1)),
        ];
        for hash in refused {
            assert_eq!(
                run(&verify_request(&hash, b"x")),
                (Err(INVALID_HASH.to_owned()), 0),
                "{hash}"
            );
        }
    }

    #[test]
    fn a_hash_whose_tail_is_not_a_salt_matches_no_password() {
        let hash = format!("$2b$04${}", "!".repeat(53));
        assert_eq!(
            run(&verify_request(&hash, b"x")),
            (Ok("false".to_owned()), 1)
        );
    }

    #[test]
    fn a_request_of_no_known_shape_is_malformed_and_does_not_start() {
        let mut requests = vec![
            vec![],
            vec![0],
            vec![3],
            vec![b'h'],
            vec![HASH],
            vec![HASH, 10],
            hash_request(10, &SALT[..15], b""),
            // A verify whose hash is shorter than its length says, or whose length is cut.
            [&[VERIFY, 60, 0][..], &HASH_OF_UXU.as_bytes()[..59]].concat(),
            vec![VERIFY],
            vec![VERIFY, 60],
        ];
        // A text payload that reached the bytes view as zeros.
        requests.push(vec![0; 40]);
        for request in requests {
            assert_eq!(run(&request), (Err(MALFORMED.to_owned()), 0), "{request:?}");
        }
    }

    #[test]
    fn a_zero_byte_in_the_hash_field_is_not_the_end_of_the_hash() {
        // A valid hash and a zero byte and more, sent as the hash: refused, and the
        // bytes after the zero are never taken for the password.
        let field = [HASH_OF_UXU.as_bytes(), &[0], b"U*U"].concat();
        let length = u16::try_from(field.len()).unwrap_or_default().to_le_bytes();
        let request = [&[VERIFY][..], &length, &field].concat();
        assert_eq!(run(&request), (Err(INVALID_HASH.to_owned()), 0));
    }

    #[test]
    fn the_password_follows_the_hash_by_its_length_and_may_hold_a_zero_byte() {
        let request = verify_request(HASH_OF_UXU, b"U*U");
        assert_eq!(run(&request), (Ok("true".to_owned()), 1));
        let with_zero = verify_request(HASH_OF_UXU, b"\0U*U");
        assert_eq!(run(&with_zero), (Ok("false".to_owned()), 1));
    }
}
