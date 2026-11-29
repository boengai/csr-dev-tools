//! Each Engine bridge's URL (ADR-0033, "Amendment, 2026-11-29: how a bridge is
//! built and shipped"). `platform` owns the `asset!()` calls, and a Bridge
//! facade takes the URL and `import()`s it. `pnpm dioxus:assets` writes the
//! files they name, so it runs before cargo compiles this crate.

use dioxus::prelude::*;

/// The probe bridge, which no Tool calls: the bridge gates run on it. dx's
/// minifier is off, so the bytes the output check parsed are the bytes shipped.
pub static PROBE: Asset = asset!(
    "/assets/bridges/bridge-probe.js",
    AssetOptions::js().with_minify(false)
);
