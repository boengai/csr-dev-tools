//! The differential test: DB Diagram's domain against what `main`'s own
//! TypeScript (`src/diagram/`) answered in Node, over `corpus.json`.
//! `corpus.mjs` writes the corpus by loading that code and running it.

#[cfg(test)]
mod ids;

use serde::Deserialize;
use serde_json::Value;

/// The corpus, as it is committed.
#[derive(Deserialize)]
pub(crate) struct Corpus {
    pub(crate) grid: Vec<Vec<Value>>,
    pub(crate) handles: Vec<ids::Handle>,
    pub(crate) reads: Vec<ids::Read>,
}

#[cfg(test)]
pub(crate) fn corpus() -> Corpus {
    serde_json::from_str(include_str!("corpus.json")).unwrap()
}
