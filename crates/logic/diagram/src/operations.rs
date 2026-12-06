//! What can be done to a document (`src/diagram/operations/`). Each takes the
//! document and gives the next one, and `None` where nothing changed, as `main`
//! gives back the same document.

pub mod columns;
pub mod dbml;
pub mod export;
pub mod import;
pub mod lifecycle;
pub mod relations;
pub mod tables;
