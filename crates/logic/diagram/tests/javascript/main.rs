//! The differential test: DB Diagram's domain against what `main`'s own
//! TypeScript (`src/diagram/`) answered in Node, over `corpus.json`.
//! `corpus.mjs` writes the corpus by loading that code and running it.
//!
//! The rows where this crate answers differently on purpose are in
//! `differences`: each says what `main` does, and the test checks what this
//! crate does instead.

#[path = "../support/fake_codecs.rs"]
#[cfg(test)]
mod fake_codecs;

#[cfg(test)]
mod differences;
#[cfg(test)]
mod edits;
#[cfg(test)]
mod ids;
#[cfg(test)]
mod restore;
#[cfg(test)]
mod validate;
#[cfg(test)]
mod writes;

use serde::Deserialize;
use serde_json::Value;

/// The corpus, as it is committed.
#[derive(Deserialize)]
pub(crate) struct Corpus {
    pub(crate) edits: Vec<edits::Script>,
    pub(crate) grid: Vec<Vec<Value>>,
    pub(crate) handles: Vec<ids::Handle>,
    pub(crate) probes: Vec<String>,
    pub(crate) reads: Vec<ids::Read>,
    pub(crate) restore: Vec<restore::Row>,
    pub(crate) validate: Vec<validate::Validation>,
    pub(crate) writes: Vec<writes::Run>,
}

#[cfg(test)]
pub(crate) fn corpus() -> Corpus {
    serde_json::from_str(include_str!("corpus.json")).unwrap()
}
