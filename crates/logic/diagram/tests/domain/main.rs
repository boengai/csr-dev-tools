//! `main`'s specs for the document and its operations (`src/diagram/*.spec.ts`
//! and `operations/*.spec.ts`), case by case. The specs that read the codecs'
//! output are here with the stand-in codecs of `support`, and `main`'s own
//! cases of those run when the codecs arrive (#245).

#[path = "../support/documents.rs"]
#[cfg(test)]
mod documents;
#[path = "../support/fake_codecs.rs"]
#[cfg(test)]
mod fake_codecs;

#[cfg(test)]
mod basics;
#[cfg(test)]
mod columns;
#[cfg(test)]
mod dbml;
#[cfg(test)]
mod json;
#[cfg(test)]
mod lifecycle;
#[cfg(test)]
mod relations;
#[cfg(test)]
mod tables;
