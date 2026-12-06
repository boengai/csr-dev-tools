//! The import and export codecs of DB Diagram against `main`'s own TypeScript
//! (`src/diagram/codecs/`): each codec's specs as native tests, and the
//! differential corpus, which `corpus.mjs` writes by loading that code and
//! running it, error text included. The tests replay it and compare.
//!
//! The rows where this crate answers differently on purpose are in
//! `differences`: each says what `main` does, and checks what this crate does
//! instead.

#[cfg(test)]
mod build;
#[cfg(test)]
mod dbml;
#[cfg(test)]
mod dbml_corpus;
#[cfg(test)]
mod differences;
#[cfg(test)]
mod rows;
#[cfg(test)]
mod sql;
#[cfg(test)]
mod sql_corpus;
