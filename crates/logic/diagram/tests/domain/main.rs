//! `main`'s specs for the document and its operations (`src/diagram/*.spec.ts`
//! and `operations/*.spec.ts`), case by case, with this crate's own codecs.

#[cfg(test)]
mod basics;
#[cfg(test)]
mod columns;
#[cfg(test)]
mod dbml;
#[path = "../support/documents.rs"]
#[cfg(test)]
mod documents;
#[cfg(test)]
mod json;
#[cfg(test)]
mod json_import;
#[cfg(test)]
mod lifecycle;
#[cfg(test)]
mod relations;
#[cfg(test)]
mod tables;
