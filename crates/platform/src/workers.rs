//! Every worker package there is (ADR-0040 §2): one closed enum, and the one
//! place that names where each package's files are served from.
//!
//! A package is a folder asset, `assets/worker-<name>-dxh<hash>/`, which `dx` ships
//! through `asset!()` and whose `entry.js` the bridge spawns as a module worker
//! ([`crate::worker`]). `pnpm dioxus:assets` (the regex worker) and
//! `pnpm dioxus:workers` (the Rust workers) write the folders before cargo
//! compiles this crate, into `crates/platform/assets/workers/worker-<name>/`.
//!
//! **The folder's name carries the hash, and the build puts it there.** `dx` 0.7.10
//! does not hash a folder asset's name, with `AssetOptions::folder()` or
//! `.with_hash_suffix(true)` (#790), and `/assets/*` is served immutable, so a
//! name that did not change with the files would serve a stale worker for good.
//! `pnpm dioxus:workers` (`scripts/dioxus/build-workers.ts`) renames each folder
//! `worker-<name>-dxh<hash of its files>` and writes one `asset!()` static per
//! folder into the generated `folders.rs` beside this file, which CI fails if it is
//! not what the build writes. `asset!()` takes a string literal, which is why the
//! name is in Rust source and not computed here.
//!
//! A worker's PR adds its variant and one arm here, and nothing else in this file;
//! its static is in `folders.rs` once the build has run:
//!
//! ```ignore
//! // in `WorkerPackage`:   Bcrypt,
//! // in `folder_url`:      Self::Bcrypt => folders::BCRYPT.to_string(),
//! ```
//!
//! [`crate::worker::WorkerBridge`] is proven in a browser on a stand-in worker
//! (`crate::worker`'s browser tests), and on each real one in the PR that ships it.

mod folders;

/// A worker that ships with the app. Each worker's PR adds its own variant
/// (ADR-0040 §2), so a `match` over it is the one list of workers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkerPackage {
    /// The background-removal worker (`crates/workers/bg-removal`): `MODNet` on
    /// tract. Its request and result are bytes, which that crate lays out. It
    /// asks in its result to be dropped ([`crate::worker::WorkerBridge::cancel`])
    /// when its memory grew too far.
    BgRemoval,
    /// The bcrypt worker (`crates/workers/bcrypt`): hashes and verifies, with the
    /// caller's salt. Its request is bytes, which that crate lays out.
    Bcrypt,
    /// The JSON Schema worker (`crates/workers/json-schema`): validates data against
    /// a schema. Its request is bytes and its result text, which that crate lays out
    /// (`request.rs`). The deadline is the caller's, with
    /// [`crate::worker::CallOptions::timeout`], and a call that is no longer wanted
    /// is stopped with [`crate::worker::WorkerBridge::cancel`].
    JsonSchema,
    /// The JavaScript regex worker (`crates/bridges/js/src/worker-regex.ts`): runs a
    /// user's `RegExp`. Its request and result are JSON text, which that folder's
    /// `worker-regex.execute.ts` lays out. The timeout and "the latest call wins"
    /// are the caller's, with [`crate::worker::CallOptions::timeout`] and
    /// [`crate::worker::WorkerBridge::cancel`].
    Regex,
    /// The Typst compile worker (`crates/workers/typst`): Markdown to the preview's
    /// page SVGs and the PDF. Its request is the Markdown as text and its result
    /// bytes, which that crate lays out (`request.rs`). The time limit is the
    /// caller's, with [`crate::worker::CallOptions::timeout`].
    Typst,
}

impl WorkerPackage {
    /// The URL of the module the bridge spawns: `entry.js` in the package's
    /// folder. Every package starts there (ADR-0040 §3).
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn entry_url(self) -> String {
        entry_url(&self.folder_url())
    }

    /// The URL of the package's folder, as `asset!()` gives it: the name the build
    /// hashed, in `folders.rs`.
    #[cfg(target_arch = "wasm32")]
    fn folder_url(self) -> String {
        match self {
            Self::Bcrypt => folders::BCRYPT.to_string(),
            Self::BgRemoval => folders::BG_REMOVAL.to_string(),
            Self::JsonSchema => folders::JSON_SCHEMA.to_string(),
            Self::Regex => folders::REGEX.to_string(),
            Self::Typst => folders::TYPST.to_string(),
        }
    }
}

/// `entry.js` inside a folder URL, whether or not the URL ends in a slash.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn entry_url(folder: &str) -> String {
    format!("{}/entry.js", folder.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `build-workers.ts` wrote: `worker-<name>-dxh<16 hex>`, which is also how the
    /// byte check reads a worker's folder.
    #[test]
    fn every_generated_folder_is_a_hashed_worker_folder() {
        for folder in folders::NAMES {
            let parts = folder
                .strip_prefix("worker-")
                .and_then(|rest| rest.rsplit_once("-dxh"));
            let hashed = parts.is_some_and(|(name, hash)| {
                !name.is_empty() && hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit())
            });
            assert!(hashed, "{folder}");
        }
    }

    #[test]
    fn the_entry_is_entry_js_in_the_folder() {
        assert_eq!(
            entry_url("/assets/worker-regex-dxh0123abcd"),
            "/assets/worker-regex-dxh0123abcd/entry.js"
        );
    }

    #[test]
    fn a_trailing_slash_in_the_folder_url_is_not_doubled() {
        assert_eq!(
            entry_url("/assets/worker-x-dxh1/"),
            "/assets/worker-x-dxh1/entry.js"
        );
        assert_eq!(
            entry_url("/assets/worker-x-dxh1//"),
            "/assets/worker-x-dxh1/entry.js"
        );
    }
}
