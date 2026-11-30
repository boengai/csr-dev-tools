//! The UI foundation (ADR-0034): the primitives, the Tool dialog frame and the
//! stylesheet and the Tool entry. The kits and shells join it in their own
//! PRs.

pub mod components;
pub mod entry;
pub mod frame;
pub mod primitives;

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
