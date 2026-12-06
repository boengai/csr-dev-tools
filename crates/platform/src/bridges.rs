//! Each Engine bridge's URL (ADR-0033, "Amendment, 2026-11-29: how a bridge is
//! built and shipped"). `platform` owns the `asset!()` calls, and a Bridge
//! facade takes the URL and `import()`s it. `pnpm dioxus:assets` writes the
//! files they name, so it runs before cargo compiles this crate.
//!
//! A bridge that bundles packages ships a licences file too, under its own
//! name, since the module's banner names it. No code reads its URL, so it is
//! `#[used]`, which keeps it in the build.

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

/// The licences of what `bridge:codemirror` bundles.
#[used]
static CODEMIRROR_LICENCES: Asset = asset!(
    "/assets/bridges/bridge-codemirror.LICENSES.txt",
    AssetOptions::builder().with_hash_suffix(false)
);

/// The same editor with JSON and SQL, for a page that shows either, which then
/// loads it for all its editors (ADR-0033 §3). The facade is the same one.
pub static CODEMIRROR_LANG: Asset = asset!(
    "/assets/bridges/bridge-codemirror-lang.js",
    AssetOptions::js().with_minify(false)
);

/// The licences of what `bridge:codemirror-lang` bundles.
#[used]
static CODEMIRROR_LANG_LICENCES: Asset = asset!(
    "/assets/bridges/bridge-codemirror-lang.LICENSES.txt",
    AssetOptions::builder().with_hash_suffix(false)
);

/// The `DOMPurify` bridge: the sanitiser of the markup pane and SVG Viewer.
/// `bridges::dompurify` is its facade.
pub static DOMPURIFY: Asset = asset!(
    "/assets/bridges/bridge-dompurify.js",
    AssetOptions::js().with_minify(false)
);

/// The licences of what `bridge:dompurify` bundles.
#[used]
static DOMPURIFY_LICENCES: Asset = asset!(
    "/assets/bridges/bridge-dompurify.LICENSES.txt",
    AssetOptions::builder().with_hash_suffix(false)
);

/// The `jsonpath-plus` bridge: the `JSONPath` Evaluator's engine (ADR-0033 §1).
/// `bridges::jsonpath` is its facade.
pub static JSONPATH: Asset = asset!(
    "/assets/bridges/bridge-jsonpath.js",
    AssetOptions::js().with_minify(false)
);

/// The licences of what `bridge:jsonpath` bundles.
#[used]
static JSONPATH_LICENCES: Asset = asset!(
    "/assets/bridges/bridge-jsonpath.LICENSES.txt",
    AssetOptions::builder().with_hash_suffix(false)
);

/// The Mermaid bridge: the Mermaid Renderer's engine (ADR-0033 §1, §3), one
/// file. `bridges::mermaid` is its facade.
pub static MERMAID: Asset = asset!(
    "/assets/bridges/bridge-mermaid.js",
    AssetOptions::js().with_minify(false)
);

/// The licences of what `bridge:mermaid` bundles.
#[used]
static MERMAID_LICENCES: Asset = asset!(
    "/assets/bridges/bridge-mermaid.LICENSES.txt",
    AssetOptions::builder().with_hash_suffix(false)
);

/// The pdf-lib bridge: Combine PDF's page merge (ADR-0033 §2), one file.
/// `bridges::pdf_lib` is its facade.
pub static PDF_LIB: Asset = asset!(
    "/assets/bridges/bridge-pdf-lib.js",
    AssetOptions::js().with_minify(false)
);

/// The licences of what `bridge:pdf-lib` bundles.
#[used]
static PDF_LIB_LICENCES: Asset = asset!(
    "/assets/bridges/bridge-pdf-lib.LICENSES.txt",
    AssetOptions::builder().with_hash_suffix(false)
);
