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

/// The `CodeMirror` bridge: the editor of the code field, with no language
/// (ADR-0033 §3). `bridges::codemirror` is its facade.
pub static CODEMIRROR: Asset = asset!(
    "/assets/bridges/bridge-codemirror.js",
    AssetOptions::js().with_minify(false)
);

/// The same editor with JSON and SQL, for a page that shows either, which then
/// loads it for all its editors (ADR-0033 §3). The facade is the same one.
pub static CODEMIRROR_LANG: Asset = asset!(
    "/assets/bridges/bridge-codemirror-lang.js",
    AssetOptions::js().with_minify(false)
);

/// The `DOMPurify` bridge: the sanitiser of the markup pane and SVG Viewer.
/// `bridges::dompurify` is its facade.
pub static DOMPURIFY: Asset = asset!(
    "/assets/bridges/bridge-dompurify.js",
    AssetOptions::js().with_minify(false)
);

/// The `jsonpath-plus` bridge: the `JSONPath` Evaluator's engine (ADR-0033 §1).
/// `bridges::jsonpath` is its facade.
pub static JSONPATH: Asset = asset!(
    "/assets/bridges/bridge-jsonpath.js",
    AssetOptions::js().with_minify(false)
);
