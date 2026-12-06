//! Every worker package there is (ADR-0040 §2): one closed enum, and the one
//! place that names where each package's files are served from.
//!
//! A package is a folder asset (ADR-0040 §2 names it `assets/worker-<name>-dxh<hex>/`),
//! which `dx` ships through `asset!()` and whose `entry.js` the bridge spawns as a module
//! worker ([`crate::worker`]). `pnpm dioxus:assets` (the regex worker) and
//! `pnpm dioxus:workers` (the Rust workers) write the folders before cargo
//! compiles this crate, into `crates/platform/assets/workers/worker-<name>/`.
//!
//! A worker's PR adds its variant and its `asset!()` here, and nothing else in
//! this file:
//!
//! ```ignore
//! static BCRYPT: Asset = asset!("/assets/workers/worker-bcrypt", AssetOptions::folder());
//! // in `WorkerPackage`:    Bcrypt,
//! // in `folder_url`:       Self::Bcrypt => BCRYPT.to_string(),
//! ```
//!
//! **Not as ADR-0040 §2 assumed:** `dx` 0.7.10 does not hash a folder asset's
//! name, with `AssetOptions::folder()` or `.with_hash_suffix(true)`: the folder
//! is `assets/worker-bcrypt/`, which `/assets/*`'s immutable caching would serve
//! stale for good. A probe build showed it, and #790 holds the options. The first
//! worker's PR settles it; the bridge takes whatever URL `folder_url` gives it.
//!
//! No worker has shipped yet, so the enum has no variants and nothing can be
//! spawned from it: [`crate::worker::WorkerBridge`] is proven in a browser on
//! a stand-in worker instead.

/// A worker that ships with the app. Each worker's PR adds its own variant
/// (ADR-0040 §2), so a `match` over it is the one list of workers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkerPackage {}

impl WorkerPackage {
    /// The URL of the module the bridge spawns: `entry.js` in the package's
    /// folder. Every package starts there (ADR-0040 §3).
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn entry_url(self) -> String {
        entry_url(&self.folder_url())
    }

    /// The URL of the package's folder, as `asset!()` hashes it.
    #[cfg(target_arch = "wasm32")]
    fn folder_url(self) -> String {
        match self {}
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
