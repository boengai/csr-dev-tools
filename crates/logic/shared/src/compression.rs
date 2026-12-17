//! The compression function of FIPS 180-4 §6, which SHA-256 and SHA-512 share.
//! They differ in word width, round count, constants and the two Σ functions.

use std::ops::{BitAnd, BitXor, Not};

pub(crate) trait Word:
    Copy + BitAnd<Output = Self> + BitXor<Output = Self> + Not<Output = Self>
{
    fn wrapping_add(self, other: Self) -> Self;
}

impl Word for u32 {
    fn wrapping_add(self, other: Self) -> Self {
        u32::wrapping_add(self, other)
    }
}

impl Word for u64 {
    fn wrapping_add(self, other: Self) -> Self {
        u64::wrapping_add(self, other)
    }
}

/// Compresses one block's message schedule into `hash`, one round per word.
/// `sum0` and `sum1` are the standard's Σ0 and Σ1.
#[expect(
    clippy::many_single_char_names,
    reason = "a to h are the names FIPS 180-4 gives the working variables"
)]
pub(crate) fn compress<W: Word, const ROUNDS: usize>(
    hash: &mut [W; 8],
    constants: &[W; ROUNDS],
    schedule: &[W; ROUNDS],
    sum0: impl Fn(W) -> W,
    sum1: impl Fn(W) -> W,
) {
    let mut working = *hash;
    for (&constant, &word) in constants.iter().zip(schedule) {
        let [a, b, c, d, e, f, g, h] = working;
        let choose = (e & f) ^ (!e & g);
        let majority = (a & b) ^ (a & c) ^ (b & c);
        let temp1 = h
            .wrapping_add(sum1(e))
            .wrapping_add(choose)
            .wrapping_add(constant)
            .wrapping_add(word);
        let temp2 = sum0(a).wrapping_add(majority);
        working = [
            temp1.wrapping_add(temp2),
            a,
            b,
            c,
            d.wrapping_add(temp1),
            e,
            f,
            g,
        ];
    }

    for (total, value) in hash.iter_mut().zip(working) {
        *total = total.wrapping_add(value);
    }
}
