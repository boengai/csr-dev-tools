//! The UI foundation (ADR-0034): the primitives, the components, the Tool
//! dialog frame, the layout shells, the stylesheet and the Tool entry. The
//! kits join it in their own PRs.

#[cfg(any(feature = "app-home", test))]
pub mod app;
pub mod components;
pub mod entry;
pub mod frame;
pub mod handoff;
pub mod kits;
mod mod_key;
pub mod primitives;
pub mod saved_text;
pub mod shells;
#[cfg(test)]
mod test_support;
pub mod text;

use dioxus::prelude::*;

/// The stylesheet Tailwind builds from `src/index.css` (ADR-0034 §5). dx
/// links it in the static head, so the first frame is styled, and copies it
/// as Tailwind wrote it: its minifier would rewrite the `oklch()` colours.
pub static STYLESHEET: Asset = asset!(
    "/assets/stylesheet.css",
    AssetOptions::css()
        .with_static_head(true)
        .with_minify(false)
);
