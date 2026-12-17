//! What a `logic(<name>)` PR changes outside its crate (`docs/quality/gates.md` →
//! "PR kinds" → "A logic PR beyond its crate"). `pr_kind` asks it for each
//! changed file.

use crate::paths::{WORKER_FOLDERS, golden_key};
use crate::pr_kind::PathContext;

/// The two files that change with the logic crate `name`, and no other:
///
/// - the generated worker folder names, when a worker is built from the crate
///   (a worker's folder is named by the hash of its files, so the logic it is
///   built from renames it; the `dioxus` job's drift check still fails a
///   `folders.rs` that is not exactly what the build writes);
/// - the golden of a Tool that uses the crate, which holds what `main`
///   answered and changes when `main`'s answer does.
pub(crate) fn file(name: &str, path: &str, ctx: &PathContext) -> bool {
    (path == WORKER_FOLDERS && ctx.worker_logic.contains(name))
        || golden_key(path).is_some_and(|key| {
            ctx.logic_users
                .get(name)
                .is_some_and(|users| users.contains(key))
        })
}
