//! Repository paths the gates name. A path for a file not built yet is the
//! one its first PR must use; that PR changes it here if it has to.

/// Generated from `tool-routes.ts` (ADR-0035 §6).
pub const REGISTRY_GENERATED: &str = "crates/registry/src/generated.rs";
/// The stylesheet Tailwind builds from `crates/ui/theme.css` (ADR-0034 §5,
/// ADR-0035 §11), by `crates/gates/scripts/stylesheet.sh`.
pub const STYLESHEET: &str = "crates/ui/assets/stylesheet.css";
/// The hand-written storage-key table (ADR-0035 §6).
pub const STORAGE_TABLE: &str = "crates/registry/src/storage.rs";
/// `app`'s ported-Tool list (ADR-0035 §7).
pub const PORTED_LIST: &str = "crates/app/src/ported_tools.rs";
pub const APP_MANIFEST: &str = "crates/app/Cargo.toml";
/// The byte-ceiling file (`docs/perf/budgets.md` → "CI byte check").
pub const CEILING_FILE: &str = "docs/perf/byte-ceilings.json";
/// The stored-value goldens (#38).
pub const GOLDENS: &str = "e2e/stored-values/golden.json";
/// The bad-input fixtures the layout contract and axe read: a `port` PR sets its
/// Tool's entry (`docs/ux/README.md`, step 3).
pub const LAYOUT_FIXTURES: &str = "e2e/parity/layout-fixtures.ts";
/// The Playwright harness, the specs and the folders' READMEs. A `gates` PR
/// changes any of it; a `port` PR only its own Tool's spec ([`tool_spec`]) and
/// the files it names above, and a `docs` PR only a README ([`is_e2e_readme`]).
pub const E2E_DIR: &str = "e2e/";
/// The perf harness's model of the static host: HTTP/2, brotli, `_headers`, the
/// app shell for an unknown URL and the 404 for a missing file under `assets/`.
/// What the headers and the cache rule do in a local run is what it answers, so
/// it changes with the rest of the gates (#971).
pub const PAGES_SERVER: &str = "e2e/perf/pages-server.ts";
/// The a11y baseline (#41).
pub const A11Y_BASELINE: &str = "e2e/parity/a11y-baseline.json";
/// The Dioxus spec filter, the one part of the Dioxus run a `port` PR changes.
pub const DIOXUS_SPEC_FILTER: &str = "e2e/parity/dioxus-filter.ts";
/// What combines the spec filter's lines into the Dioxus run's filter.
pub const DIOXUS_JOURNEYS: &str = "e2e/parity/dioxus-journeys.ts";
/// The Dioxus Playwright config: the CSP project and the fixture's alias.
pub const DIOXUS_CONFIG: &str = "playwright.dioxus.config.ts";
/// The post-migration CSP (ADR-0033 Decision 6).
pub const POST_MIGRATION_CSP: &str = "docs/quality/post-migration-csp.txt";
/// The CSP fixture (docs/quality/gates.md → "CSP").
pub const CSP_FIXTURE: &str = "e2e/parity/csp.ts";
/// The fixture's must-fail check.
pub const CSP_CHECK: &str = "e2e/parity/csp.spec.ts";
/// The tsconfig that hands the fixture to every Dioxus spec.
pub const CSP_TSCONFIG: &str = "e2e/tsconfig.dioxus.json";
/// The two-engine check that a stamped Tool page downloads each module once.
pub const DOWNLOAD_CHECK: &str = "e2e/parity/wasm-downloads.spec.ts";
/// The stamper's inline script. The CSP allows its hash and no other inline
/// script, so its bytes are part of the policy.
pub const EARLY_FETCH_SCRIPT: &str = "scripts/dioxus/wasm-early-fetch.js";
/// The one file of `platform` that holds each Engine bridge's `asset!()` URL
/// (ADR-0033, "Amendment, 2026-11-29: how a bridge is built and shipped").
pub const BRIDGE_URLS: &str = "crates/platform/src/bridges.rs";
/// The one file of `platform` that holds the `WorkerPackage` enum and each
/// worker's `asset!()` URL (ADR-0040 §2). The worker bridge's PR (#173) writes
/// it, and changes this path if it names the file otherwise.
pub const WORKER_URLS: &str = "crates/platform/src/workers.rs";
/// The generated file of `platform` that holds each worker folder's `asset!()`
/// with its content hash in the folder name (ADR-0040 §2, #790). `dx` 0.7.10 does
/// not hash a folder asset's name, so `scripts/dioxus/build-workers.ts` does and
/// writes it here, where the `WorkerPackage` URLs read it. Every worker's PR
/// regenerates it, and CI fails a copy that is not what the script writes now.
pub const WORKER_FOLDERS: &str = "crates/platform/src/workers/folders.rs";
/// What the first Rust worker's PR brings, a file and its specs: the build
/// script and the entry template every worker starts from (ADR-0040 §3, §8).
pub const RUST_WORKER_BUILD: [&str; 2] = [
    "scripts/dioxus/build-workers.",
    "scripts/dioxus/worker-entry.template.",
];
/// The regex worker's source and specs, under the bridges package (ADR-0040 §4).
pub const REGEX_WORKER_SOURCE: &str = "crates/bridges/js/src/worker-regex.";
/// Its entry in the Vite library build and the declared-files list.
pub const REGEX_WORKER_BUILD: [&str; 2] = [
    "crates/bridges/js/build.ts",
    "crates/bridges/js/bridges.json",
];
/// pnpm's lockfile, which the root package and the bridges package share.
pub const LOCKFILE: &str = "pnpm-lock.yaml";
/// What a `bridge(<name>)` PR changes outside its crate: the bridge's URL, the
/// lockfile of the npm packages it declares, and its own row.
pub const BRIDGE_PR_FILES: [&str; 3] = [BRIDGE_URLS, LOCKFILE, CEILING_FILE];
/// The bundle that holds the home page's default widgets (ADR-0035,
/// "Amendment, 2026-12-10: a bundle"): one lazily loaded module over the Tools
/// of the six widgets a first visit shows.
pub const HOME_BUNDLE: &str = "crates/bundles/home-widgets/";
/// The member the root manifest adds for it: the glob every bundle comes under.
pub const BUNDLE_MEMBER: &str = "crates/bundles/*";
/// The Tools of the home page's default widgets (`DEFAULTS` in
/// `crates/ui/src/app/layout.rs`). The bundle calls each one's entry, so each
/// makes it `pub`; the `app(home)` PR may change that one word and nothing else
/// in these Tools.
pub const HOME_WIDGET_TOOLS: [&str; 6] = [
    "json-formatter",
    "uuid-generator",
    "base64-codec",
    "jwt-decoder",
    "unix-timestamp",
    "regex-tester",
];
/// What the stamper changes to fetch the bundle's module with the home page:
/// the one file that names the early fetches, and its spec.
pub const HOME_STAMPER_FILES: [&str; 2] = [
    "scripts/dioxus/early-fetch.ts",
    "scripts/dioxus/stamp-build.spec.ts",
];

/// The one file of a default widget's Tool that the `app(home)` PR may change:
/// its crate root, where the entry is.
pub fn home_widget_entry_file(path: &str) -> bool {
    HOME_WIDGET_TOOLS
        .iter()
        .any(|key| path == format!("crates/tools/{key}/src/lib.rs"))
}

/// The registry's source.
pub const TOOL_ROUTES: &str = "scripts/dioxus/tool-routes.ts";

const GATE_FILES: [&str; 20] = [
    "Cargo.toml",
    "clippy.toml",
    "rustfmt.toml",
    "deny.toml",
    ".jscpd.json",
    "rust-toolchain.toml",
    CEILING_FILE,
    A11Y_BASELINE,
    POST_MIGRATION_CSP,
    CSP_FIXTURE,
    CSP_CHECK,
    CSP_TSCONFIG,
    DIOXUS_CONFIG,
    DIOXUS_JOURNEYS,
    DOWNLOAD_CHECK,
    EARLY_FETCH_SCRIPT,
    PAGES_SERVER,
    "crates/logic/README.md",
    "crates/tools/README.md",
    "crates/workers/README.md",
];

/// A patched third-party crate the root `[patch.crates-io]` points at: every
/// crate that takes it builds against this copy, not the checksummed one.
pub const VENDORED_CRATES: &str = "wasm/vendor/";

const GATE_DIRS: [&str; 4] = [
    "crates/gates/",
    ".github/workflows/",
    "docs/quality/pr/",
    VENDORED_CRATES,
];

/// A gate file decides what CI accepts (`docs/quality/gates.md` → "Gate files").
pub fn is_gate_file(path: &str) -> bool {
    GATE_FILES.contains(&path) || GATE_DIRS.iter().any(|dir| path.starts_with(dir))
}

/// Lockfiles and generated files, which the size warning does not count.
pub fn is_generated(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    matches!(name, "Cargo.lock" | LOCKFILE)
        || path == REGISTRY_GENERATED
        || path == WORKER_FOLDERS
        || path == STYLESHEET
}

/// Files that follow any code change, so every kind but `docs` may change
/// them: the lockfile, the stylesheet, since Tailwind reads class names from
/// every `.rs` file under `crates/`, and the notice of an embedded font, which
/// the font notices check wants with the font (`docs/quality/gates.md`).
pub fn follows_code(path: &str) -> bool {
    path == "Cargo.lock"
        || path == STYLESHEET
        || (path.starts_with(&format!("{}/", crate::font_notices::NOTICE_DIR))
            && std::path::Path::new(path)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("txt")))
}

/// The two files of a Tool that hold what `main` answered, which a
/// `logic(<name>)` PR changes with the logic they mirror: the golden, and the
/// differences the Tool is allowed from it.
pub const GOLDEN_FILES: [&str; 2] = [
    "tests/javascript/corpus.json",
    "tests/javascript/differences.json",
];

/// The key of the Tool whose golden or differences file this is.
pub fn golden_key(path: &str) -> Option<&str> {
    let (key, tail) = path.strip_prefix("crates/tools/")?.split_once('/')?;
    GOLDEN_FILES.contains(&tail).then_some(key)
}

/// The key of the Tool whose own spec a path is, if any: `e2e/<key>.spec.ts`,
/// straight under `e2e/`. A spec that holds several Tools' journeys (`e2e/encoding-tools.spec.ts`)
/// names no Tool, so only a `gates` PR changes it.
pub fn tool_spec(path: &str) -> Option<&str> {
    path.strip_prefix(E2E_DIR)?
        .strip_suffix(".spec.ts")
        .filter(|key| !key.contains('/'))
}

/// A README in a folder under `e2e/`, which a `docs` PR may change.
pub fn is_e2e_readme(path: &str) -> bool {
    path.starts_with(E2E_DIR) && path.ends_with("/README.md") && !is_gate_file(path)
}

/// The key of the Tool crate a path is in, if any.
pub fn tool_key(path: &str) -> Option<&str> {
    path.strip_prefix("crates/tools/")?
        .split_once('/')
        .map(|(key, _)| key)
}

/// The name of the logic crate a path is in, if any.
pub fn logic_name(path: &str) -> Option<&str> {
    path.strip_prefix("crates/logic/")?
        .split_once('/')
        .map(|(name, _)| name)
}
