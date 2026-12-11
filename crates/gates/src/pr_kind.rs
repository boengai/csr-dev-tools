//! The path check by PR kind, the gate-file mixing check and the size warning
//! (`docs/quality/gates.md` → "PR kinds").

use std::collections::{BTreeMap, BTreeSet};

use crate::Finding;
use crate::home_pr;
use crate::logic_pr;
use crate::paths::{
    APP_MANIFEST, BRIDGE_PR_FILES, CEILING_FILE, DIOXUS_SPEC_FILTER, EARLY_FETCH_SCRIPT, GOLDENS,
    LAYOUT_FIXTURES, PORTED_LIST, REGEX_WORKER_BUILD, REGEX_WORKER_SOURCE, RUST_WORKER_BUILD,
    STORAGE_TABLE, WORKER_FOLDERS, WORKER_URLS, follows_code, is_gate_file, is_generated,
    logic_name, tool_key,
};
use crate::worker_files::is_js_worker;

/// Above this many changed lines a PR gets a warning, never a failure.
pub const SIZE_WARNING_LINES: usize = 1000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Port { key: String },
    Split { name: String },
    Shell { layout: String },
    Foundation { layer: String, part: String },
    Gates,
    Docs,
    Sync,
}

impl Kind {
    /// Whether this is a `bridge(<name>)` PR.
    pub fn is_bridge(&self) -> bool {
        matches!(self, Self::Foundation { layer, .. } if layer == "bridge")
    }

    /// Whether this is the `app(home)` PR, the one that brings the home page's
    /// default-widgets bundle.
    pub fn is_home(&self) -> bool {
        matches!(self, Self::Foundation { layer, part } if layer == "app" && part == "home")
    }

    /// The kind as a PR title names it.
    pub fn label(&self) -> String {
        match self {
            Self::Port { key } => format!("port({key})"),
            Self::Split { name } => format!("split({name})"),
            Self::Shell { layout } => format!("shell({layout})"),
            Self::Foundation { layer, part } => format!("{layer}({part})"),
            Self::Gates => "gates".to_owned(),
            Self::Docs => "docs".to_owned(),
            Self::Sync => "sync".to_owned(),
        }
    }
}

const FOUNDATION_LAYERS: [&str; 8] = [
    "ui", "platform", "bridge", "persist", "registry", "worker", "app", "logic",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub added: usize,
    pub removed: usize,
}

impl ChangedFile {
    pub fn new(path: impl Into<String>, added: usize, removed: usize) -> Self {
        Self {
            path: path.into(),
            added,
            removed,
        }
    }
}

/// What the path check needs to know about the tree beyond the diff.
#[derive(Clone, Debug, Default)]
pub struct PathContext {
    /// For each logic crate (by `<name>`), the keys of the Tools that use it.
    pub logic_users: BTreeMap<String, BTreeSet<String>>,
    /// The logic crates (by `<name>`) that a worker is built from, directly or
    /// through other logic crates.
    pub worker_logic: BTreeSet<String>,
    /// The one member the PR adds to the root manifest, when that is the
    /// manifest's only change (`pr_source::added_member`).
    pub added_member: Option<String>,
    /// The files whose whole change is the one word `pub` before the entry
    /// function (`entry_edit::is_pub_only`, read from the diff in CI). Only
    /// the `app(home)` PR's default-widget Tool files can use it.
    pub pub_only_entries: BTreeSet<String>,
}

/// Reads the PR kind from the title's prefix.
pub fn parse_title(title: &str) -> Result<Kind, Finding> {
    let reject = || {
        Finding::new(
            "pr-kind",
            title,
            0,
            "the title must start with a PR kind: port(<key>), split(<crate>), shell(<layout>), \
             ui(…)/platform(…)/bridge(…)/persist(…)/registry(…)/worker(…)/app(…)/logic(…), gates:, docs:, \
             or `chore: sync main into develop`",
        )
    };
    if title.starts_with("chore: sync main into develop") {
        return Ok(Kind::Sync);
    }
    let (prefix, summary) = title.split_once(": ").ok_or_else(reject)?;
    if summary.trim().is_empty() {
        return Err(reject());
    }
    match prefix {
        "gates" => return Ok(Kind::Gates),
        "docs" => return Ok(Kind::Docs),
        _ => {}
    }
    let (word, rest) = prefix.split_once('(').ok_or_else(reject)?;
    let arg = rest
        .strip_suffix(')')
        .filter(|arg| is_kebab(arg))
        .ok_or_else(reject)?
        .to_owned();
    match word {
        "port" => Ok(Kind::Port { key: arg }),
        "split" => Ok(Kind::Split { name: arg }),
        "shell" => Ok(Kind::Shell { layout: arg }),
        layer if FOUNDATION_LAYERS.contains(&layer) => Ok(Kind::Foundation {
            layer: layer.to_owned(),
            part: arg,
        }),
        _ => Err(reject()),
    }
}

fn is_kebab(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Fails each changed file outside the kind's set. A gate file outside the
/// set is reported as mixing, so the message says what to do: a `gates` PR.
pub fn check_paths(kind: &Kind, files: &[ChangedFile], ctx: &PathContext) -> Vec<Finding> {
    if *kind == Kind::Sync {
        return Vec::new();
    }
    // A shell PR's one proof Tool: the first Tool it touches. Files of any
    // other Tool fall outside that Tool's `port` set.
    let proof_tool = files
        .iter()
        .find_map(|file| tool_key(&file.path))
        .unwrap_or_default();
    files
        .iter()
        .filter(|file| !allowed(kind, &file.path, proof_tool, ctx))
        .map(|file| outside_kind(kind, &file.path))
        .collect()
}

fn outside_kind(kind: &Kind, path: &str) -> Finding {
    if is_gate_file(path) && *kind != Kind::Gates {
        Finding::new(
            "gate-file-mixing",
            path,
            0,
            "a gate file changes only in a `gates: …` PR of its own",
        )
    } else {
        Finding::new(
            "pr-paths",
            path,
            0,
            format!(
                "outside what a `{}` PR may change (docs/quality/gates.md → PR kinds)",
                kind.label()
            ),
        )
    }
}

fn allowed(kind: &Kind, path: &str, proof_tool: &str, ctx: &PathContext) -> bool {
    match kind {
        Kind::Port { key } => in_port_set(key, path, ctx),
        Kind::Split { name } => {
            follows_code(path)
                || logic_name(path) == Some(name.as_str())
                || path.starts_with(&format!("wasm/crates/{name}/"))
        }
        Kind::Shell { .. } => path.starts_with("crates/ui/") || in_port_set(proof_tool, path, ctx),
        Kind::Foundation { layer, part } => {
            let roots = foundation_roots(layer, part);
            let adds_own_member = path == "Cargo.toml"
                && ctx.added_member.as_deref().is_some_and(|member| {
                    roots
                        .iter()
                        .any(|root| root.trim_end_matches('/') == member)
                });
            path == APP_MANIFEST
                || (kind.is_bridge() && BRIDGE_PR_FILES.contains(&path))
                || (layer == "worker" && worker_pr_file(part, path))
                // For the rows of the app's late-loaded modules; the row check
                // (`ceiling_rows.rs`) holds it to those.
                || (layer == "app" && path == CEILING_FILE)
                || follows_code(path)
                || adds_own_member
                || (layer == "logic" && logic_pr::file(part, path, ctx))
                || (kind.is_home() && home_pr::file(path, ctx))
                // A gate file inside a layer's directory stays a gate file.
                || (path != EARLY_FETCH_SCRIPT && roots.iter().any(|root| path.starts_with(root)))
        }
        Kind::Gates => {
            is_gate_file(path)
                || path.starts_with("docs/quality/")
                || path.starts_with("docs/adr/")
                || follows_code(path)
        }
        Kind::Docs => {
            !is_gate_file(path)
                && ((path.starts_with("docs/") && !path.starts_with("docs/quality/"))
                    || matches!(
                        path,
                        "CONTEXT.md" | "CONTRIBUTING.md" | "CLAUDE.md" | "README.md"
                    )
                    || path.starts_with(".claude/"))
        }
        Kind::Sync => true,
    }
}

fn in_port_set(key: &str, path: &str, ctx: &PathContext) -> bool {
    if tool_key(path) == Some(key) {
        return true;
    }
    if let Some(name) = logic_name(path) {
        return ctx
            .logic_users
            .get(name)
            .is_none_or(|users| users.iter().all(|user| user == key));
    }
    [
        APP_MANIFEST,
        PORTED_LIST,
        CEILING_FILE,
        STORAGE_TABLE,
        GOLDENS,
        DIOXUS_SPEC_FILTER,
        LAYOUT_FIXTURES,
    ]
    .contains(&path)
        || follows_code(path)
}

/// What a `worker(<name>)` PR changes outside its crate (ADR-0040 §8): its
/// `WorkerPackage` variant, the generated file of folder names its variant reads
/// (`workers/folders.rs`, #790), its row, the ignore line for the worker output
/// folders (whichever worker ships the first folder needs it, the regex worker
/// included), and the build it brings. The JavaScript regex worker brings its
/// source and its entry in the bridges' Vite build; a Rust worker, the Rust
/// worker build and its `pnpm` scripts, which only the first one changes.
fn worker_pr_file(name: &str, path: &str) -> bool {
    if [WORKER_URLS, WORKER_FOLDERS, CEILING_FILE, ".gitignore"].contains(&path) {
        return true;
    }
    if is_js_worker(name) {
        return path.starts_with(REGEX_WORKER_SOURCE) || REGEX_WORKER_BUILD.contains(&path);
    }
    path == "package.json"
        || RUST_WORKER_BUILD
            .iter()
            .any(|build| path.starts_with(build))
}

fn foundation_roots(layer: &str, part: &str) -> Vec<String> {
    match layer {
        "ui" => vec!["crates/ui/".into()],
        "platform" => vec!["crates/platform/".into()],
        "bridge" => vec!["crates/bridges/".into()],
        "persist" => vec!["crates/persist/".into()],
        "registry" => vec!["crates/registry/".into(), "scripts/dioxus/".into()],
        "worker" => vec![format!("crates/workers/{part}/")],
        "app" => vec!["crates/app/".into()],
        "logic" => vec![format!("crates/logic/{part}/")],
        _ => Vec::new(),
    }
}

/// The warning shown above [`SIZE_WARNING_LINES`] changed lines, not
/// counting lockfiles and generated files.
pub fn size_warning(files: &[ChangedFile]) -> Option<String> {
    let lines: usize = files
        .iter()
        .filter(|file| !is_generated(&file.path))
        .map(|file| file.added + file.removed)
        .sum();
    (lines > SIZE_WARNING_LINES).then(|| {
        format!("{lines} changed lines, over {SIZE_WARNING_LINES}: consider splitting this PR")
    })
}
