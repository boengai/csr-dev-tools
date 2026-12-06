//! The Bridge facades (ADR-0033 §2, ADR-0035 §8): one module per library in
//! `js/`. Tool and `ui` code calls these and never sees a `wasm-bindgen` or
//! `js-sys` type.
//!
//! A bridge is a file of its own, loaded on first use. `platform` owns its
//! URL, and the caller hands that URL to the facade. `CodeMirror` has two
//! bridges, and one facade for both.
//!
//! On the host target no bridge can load, so `ui` and Tools build and run
//! native tests. Browser behaviour is for the Playwright suites, which reach a
//! bridge through the first Tool that uses it.

pub mod codemirror;
pub mod dompurify;
mod error;
pub mod jsonpath;
#[cfg(target_arch = "wasm32")]
mod loader;
pub mod mermaid;
pub mod monaco;
pub mod pdf_lib;
pub mod pdfjs;
mod sanitized;
#[cfg(test)]
mod testing;

pub use error::BridgeError;
pub use sanitized::SanitizedMarkup;
