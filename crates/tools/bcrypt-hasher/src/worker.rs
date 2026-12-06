//! The calls to the bcrypt worker, as its PR (#845) lays them out: bytes in,
//! text out. A hash request is `[1, cost, salt (16 bytes), password…]` and a
//! verify request is `[2, hash length (2 bytes, little-endian), hash…,
//! password…]`; the answer is the hash, or `"true"` or `"false"`.

use std::time::Duration;

use platform::clock;
use platform::random;
use platform::worker::{CallOptions, Payload, WorkerBridge, WorkerError};
use platform::workers::WorkerPackage;

const HASH: u8 = 1;
const VERIFY: u8 = 2;
const SALT_LENGTH: usize = 16;
/// The bytes of a password bcrypt reads.
const LONGEST_PASSWORD: usize = 72;

/// What of `password` the worker is sent: its first 72 bytes, which are all
/// bcrypt reads, so a long paste is not copied across for nothing. A cut in
/// the middle of a character is no matter: the worker takes bytes.
fn read_by_bcrypt(password: &str) -> &[u8] {
    let bytes = password.as_bytes();
    bytes.get(..LONGEST_PASSWORD).unwrap_or(bytes)
}

/// Why a call has no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// The visitor stopped it: not a failure to report.
    Cancelled,
    /// Anything else. `main` tells the visitor one thing for every one of them,
    /// and not what the worker said.
    Failed,
}

/// The bridge to the one worker the page keeps for bcrypt.
fn bridge() -> WorkerBridge {
    WorkerBridge::shared(WorkerPackage::Bcrypt)
}

/// Terminates the worker, and so ends a call in flight with
/// [`Failure::Cancelled`]. The next call starts a new one.
pub(crate) fn cancel() {
    bridge().cancel();
}

/// A hash request for `password` (its first 72 bytes) at `cost`, with the
/// 16-byte `salt` the worker is not given a source of.
pub(crate) fn hash_request(password: &str, cost: u32, salt: [u8; SALT_LENGTH]) -> Vec<u8> {
    let mut request = vec![HASH, u8::try_from(cost).unwrap_or(u8::MAX)];
    request.extend_from_slice(&salt);
    request.extend_from_slice(read_by_bcrypt(password));
    request
}

/// A verify request. A hash of 65,536 bytes or more cannot be sent: it is no
/// hash, and the Tool has refused it before this.
pub(crate) fn verify_request(password: &str, hash: &str) -> Option<Vec<u8>> {
    let length = u16::try_from(hash.len()).ok()?;
    let mut request = vec![VERIFY];
    request.extend_from_slice(&length.to_le_bytes());
    request.extend_from_slice(hash.as_bytes());
    request.extend_from_slice(read_by_bcrypt(password));
    Some(request)
}

/// The text the worker answered, or why there is none.
pub(crate) fn answer(reply: Result<Payload, WorkerError>) -> Result<String, Failure> {
    match reply {
        Ok(Payload::Text(text)) => Ok(text),
        Err(WorkerError::Cancelled) => Err(Failure::Cancelled),
        Ok(Payload::Bytes(_)) | Err(_) => Err(Failure::Failed),
    }
}

async fn call(request: Vec<u8>) -> Result<String, Failure> {
    answer(
        bridge()
            .call(Payload::bytes(request), CallOptions::new())
            .await,
    )
}

/// What a finished hash run has: the hash, and how long the call took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hashed {
    pub(crate) hash: String,
    pub(crate) elapsed: Duration,
}

/// What a finished verify run has: whether the password matches, and how long
/// the call took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Verified {
    pub(crate) matched: bool,
    pub(crate) elapsed: Duration,
}

/// The page's clock, or zero where there is none.
fn now() -> Duration {
    clock::now().unwrap_or_default()
}

/// Hashes `password` at `cost`, with a salt of the browser's own. The time
/// runs from here, so it takes in starting the worker, as `main`'s does.
pub(crate) async fn hash(password: String, cost: u32) -> Result<Hashed, Failure> {
    let start = now();
    let mut salt = [0_u8; SALT_LENGTH];
    random::fill(&mut salt).map_err(|_| Failure::Failed)?;
    let hash = call(hash_request(&password, cost, salt)).await?;
    Ok(Hashed {
        hash,
        elapsed: now().saturating_sub(start),
    })
}

/// Checks `password` against `hash`, which the Tool has found to be one. A
/// hash with a character outside ASCII is 60 UTF-16 units and more than 60
/// bytes: `main`'s worker answers `false` for it, and so it is, with no worker
/// asked, since the worker refuses it as a hash.
pub(crate) async fn verify(password: String, hash: String) -> Result<Verified, Failure> {
    let start = now();
    if !hash.is_ascii() {
        return Ok(Verified {
            matched: false,
            elapsed: now().saturating_sub(start),
        });
    }
    let request = verify_request(&password, &hash).ok_or(Failure::Failed)?;
    let matched = call(request).await? == "true";
    Ok(Verified {
        matched,
        elapsed: now().saturating_sub(start),
    })
}
