//! The cases of `main`'s `src/utils/password.spec.ts`, over a source of
//! numbers the test controls.

use super::*;

const ALL: [Set; 4] = [Set::Uppercase, Set::Lowercase, Set::Digits, Set::Symbols];

const NONE: [Set; 0] = [];

/// A source that gives each number of `draws` once, and then says it has no
/// more.
fn scripted(draws: &[u32]) -> impl FnMut() -> Result<u32, &'static str> {
    let mut draws = draws.iter().copied();
    move || draws.next().ok_or("out of numbers")
}

/// A source of 32-bit numbers: xorshift, which the tests seed. Which numbers
/// it gives does not matter, only that they vary. It runs out after more draws
/// than any test needs, so a mutated draw that would loop for ever is an error
/// instead.
fn varying(mut state: u32) -> impl FnMut() -> Result<u32, &'static str> {
    let mut left = 100_000_u32;
    move || {
        left = left.checked_sub(1).ok_or("out of numbers")?;
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        Ok(state)
    }
}

fn made(length: f64, sets: &[Set]) -> String {
    generate(length, sets, varying(0x9E37_79B9)).unwrap()
}

fn made_with(seed: u32, length: f64, sets: &[Set]) -> String {
    generate(length, sets, varying(seed)).unwrap()
}

/// What the algorithm in `password.ts` gives for these numbers: a character of
/// each set, then four from the whole pool, then the shuffle.
#[test]
fn the_numbers_fix_the_password() {
    let draws = [3, 7, 11, 13, 100, 200, 300, 400, 1, 2, 3, 4, 5, 6, 7];
    assert_eq!(
        generate(8.0, &ALL, scripted(&draws)).as_deref(),
        Ok("YQDgI+1h")
    );
}

#[test]
fn no_set_on_is_the_lowercase_letters() {
    let mut draws = vec![5];
    draws.extend(1..40);
    assert_eq!(
        generate(8.0, &NONE, scripted(&draws)).as_deref(),
        Ok("gdfhbecf")
    );
}

/// 2³² is not a multiple of 26: the last 22 numbers would favour the first
/// letters, so they are drawn again.
#[test]
fn a_draw_in_the_uneven_tail_is_thrown_away() {
    let mut next = scripted(&[4_294_967_274, 5]);
    assert_eq!(below(26, &mut next), Ok(5));
    let mut next = scripted(&[4_294_967_273]);
    assert_eq!(below(26, &mut next), Ok(25));
    let mut next = scripted(&[u32::MAX, 4_294_967_274, 4_294_967_275, 26 * 3 + 2]);
    assert_eq!(below(26, &mut next), Ok(2));
}

#[test]
fn a_number_that_divides_2_to_the_32_has_no_tail() {
    let mut next = scripted(&[u32::MAX]);
    assert_eq!(below(16, &mut next), Ok(15));
    let mut next = scripted(&[0]);
    assert_eq!(below(1, &mut next), Ok(0));
}

#[test]
fn the_sources_error_is_the_result() {
    assert_eq!(
        generate(8.0, &ALL, scripted(&[1, 2, 3])),
        Err("out of numbers")
    );
    assert_eq!(
        generate(8.0, &ALL, || Err::<u32, _>("no random")),
        Err("no random")
    );
}

#[test]
fn the_length_is_what_was_asked_for() {
    assert_eq!(made(16.0, &ALL).len(), 16);
    assert_eq!(made(32.0, &ALL).len(), 32);
    assert_eq!(made(8.0, &ALL).len(), 8);
    assert_eq!(made(128.0, &ALL).len(), 128);
}

#[test]
fn a_length_out_of_range_is_held_to_it() {
    assert_eq!(made(3.0, &ALL).len(), 8);
    assert_eq!(made(200.0, &ALL).len(), 128);
    assert_eq!(made(f64::NEG_INFINITY, &ALL).len(), 8);
    assert_eq!(made(f64::INFINITY, &ALL).len(), 128);
    assert_eq!(made(-5.0, &ALL).len(), 8);
}

#[test]
fn a_fractional_length_is_floored() {
    assert_eq!(made(20.7, &ALL).len(), 20);
    assert_eq!(made(8.99, &ALL).len(), 8);
    assert_eq!(made(127.5, &ALL).len(), 127);
}

#[test]
fn a_length_that_is_not_a_number_is_16() {
    assert_eq!(made(f64::NAN, &ALL).len(), 16);
}

#[test]
fn one_set_on_draws_from_it_alone() {
    let upper = made(32.0, &[Set::Uppercase]);
    assert!(upper.bytes().all(|c| c.is_ascii_uppercase()), "{upper}");
    let lower = made(32.0, &[Set::Lowercase]);
    assert!(lower.bytes().all(|c| c.is_ascii_lowercase()), "{lower}");
    let digits = made(32.0, &[Set::Digits]);
    assert!(digits.bytes().all(|c| c.is_ascii_digit()), "{digits}");
    let symbols = made(32.0, &[Set::Symbols]);
    assert!(symbols.bytes().all(|c| SYMBOLS.contains(&c)), "{symbols}");
}

#[test]
fn every_set_on_has_a_character_of_each() {
    for seed in 1..=40 {
        let password = made_with(seed, 16.0, &ALL);
        assert!(
            password.bytes().any(|c| c.is_ascii_uppercase()),
            "{password}"
        );
        assert!(
            password.bytes().any(|c| c.is_ascii_lowercase()),
            "{password}"
        );
        assert!(password.bytes().any(|c| c.is_ascii_digit()), "{password}");
        assert!(password.bytes().any(|c| SYMBOLS.contains(&c)), "{password}");
    }
}

#[test]
fn no_set_on_falls_back_to_lowercase_at_the_length_asked() {
    let password = made(32.0, &NONE);
    assert_eq!(password.len(), 32);
    assert!(
        password.bytes().all(|c| c.is_ascii_lowercase()),
        "{password}"
    );
}

#[test]
fn other_numbers_give_another_password() {
    assert_ne!(made_with(1, 16.0, &ALL), made_with(2, 16.0, &ALL));
    let mut next = varying(7);
    let first = generate(16.0, &ALL, &mut next).unwrap();
    let second = generate(16.0, &ALL, &mut next).unwrap();
    assert_ne!(first, second);
}

/// Each swap, from the last character down to the second, is with the
/// character the draw names: with every draw 0, each goes to the front in turn.
#[test]
fn the_shuffle_swaps_each_character_from_the_end_with_one_drawn() {
    assert_eq!(
        generate(8.0, &ALL, scripted(&[0; 15])).as_deref(),
        Ok("a0!AAAAA")
    );
}

#[test]
fn a_count_is_whole_and_held_to_1_through_20() {
    assert_eq!(count(1.0), 1);
    assert_eq!(count(3.9), 3);
    assert_eq!(count(20.0), 20);
    assert_eq!(count(21.0), 20);
    assert_eq!(count(0.0), 1);
    assert_eq!(count(-4.0), 1);
}
