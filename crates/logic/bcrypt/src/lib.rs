//! bcrypt, for the Bcrypt Hasher's worker. The caller supplies the salt, so
//! the same inputs always give the same hash.

use std::fmt;

mod bcrypt;
mod blowfish;
mod tables;

/// A cost factor [`hash_password`] takes: 4 to 31.
#[derive(Clone, Copy, Debug)]
pub struct Cost(u32);

impl Cost {
    pub fn new(rounds: u32) -> Result<Self, CostOutOfRange> {
        if !(4..=31).contains(&rounds) {
            return Err(CostOutOfRange);
        }
        Ok(Self(rounds))
    }
}

#[derive(Debug)]
pub struct CostOutOfRange;

impl fmt::Display for CostOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Cost must be between 4 and 31")
    }
}

/// The 60-character `$2b$` hash of `password`. Only its first 72 bytes count.
pub fn hash_password(password: &[u8], cost: Cost, salt: &[u8; 16]) -> String {
    bcrypt::hash_password(password, cost.0, salt)
}

/// Whether `password` matches a `$2a$`, `$2b$` or `$2y$` hash. A string that
/// is not such a hash matches no password.
///
/// The cost is read from `hash` and is not limited to [`Cost`]'s range. The
/// work doubles with each step, so a caller that takes untrusted hashes limits
/// the cost first.
pub fn verify_password(password: &[u8], hash: &str) -> bool {
    bcrypt::verify(password, hash)
}
