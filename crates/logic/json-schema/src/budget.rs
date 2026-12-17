//! How much checking a schema and some data ask for, worked out before any is
//! done. The engine collects errors by walking the schema once for every value
//! that reaches it, and a `$ref` walks its target again where it is used: a
//! definition that refers to the next one twice, forty times over, is a walk of
//! 2⁴⁰ steps for a value that conforms. Nothing in the engine can be stopped
//! once it runs, so a request past [`MAX_WORK`] is refused before it starts.

use serde_json::Value;

use crate::measure::measure;
use crate::scan::{depth, nodes};

/// The most schema nodes times data nodes that are checked: a few seconds of
/// work in the browser. A schema of 200 nodes may be checked against 2.5
/// million values. Both counts are upper bounds, since a `properties` keyword
/// reaches only the members that are there, so a request is refused only when
/// its worst case is far past anything a person pastes.
pub const MAX_WORK: u64 = 500_000_000;

/// The most that every violation is listed for. The engine builds each
/// violation it finds before it hands any over, and a request may find one for
/// each step of its work, so a larger request is only asked whether it is valid
/// and for its first violation.
pub const MAX_LISTED_WORK: u64 = 250_000;

/// Where the work is cut: what is listed in full, and what is done at all.
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    pub(crate) listed: u64,
    pub(crate) most: u64,
}

/// What the page does.
pub(crate) const LIMITS: Limits = Limits {
    listed: MAX_LISTED_WORK,
    most: MAX_WORK,
};

/// How much of a request is done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Work {
    /// All of it, listing every violation.
    List,
    /// The verdict and the first violation, which is built alone.
    First,
    /// None of it.
    Refuse,
}

/// What is done of `data` against `schema`.
pub(crate) fn work_for(schema: &Value, data: &Value, limits: Limits) -> Work {
    let size = measure(schema);
    // A schema that reaches its own definition by `fan` paths from each level
    // is walked `fan` times as often for each level of the data it descends.
    let depth = u32::try_from(depth(data)).unwrap_or(u32::MAX);
    let steps = size
        .work
        .saturating_mul(nodes(data))
        .saturating_mul(size.fan.checked_pow(depth).unwrap_or(u64::MAX));
    match steps {
        steps if steps <= limits.listed => Work::List,
        steps if steps <= limits.most => Work::First,
        _ => Work::Refuse,
    }
}
