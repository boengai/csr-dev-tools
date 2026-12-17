//! What the `app(home)` PR may change beyond `crates/app` (docs/quality/gates.md
//! → "PR kinds"): the home-widgets bundle, its workspace glob, the stamper's two
//! files, and in a default widget's Tool the one `fn` → `pub fn` line of its
//! entry. Each other file of those Tools, each other Tool and each other kind
//! stays outside.

use gates::paths::HOME_WIDGET_TOOLS;
use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};

const HOME: &str = "app(home): the six default widgets in one module";
const ENTRY: &str = "crates/tools/json-formatter/src/lib.rs";

fn context(added_member: Option<&str>, pub_only: &[&str]) -> PathContext {
    PathContext {
        added_member: added_member.map(str::to_owned),
        pub_only_entries: pub_only.iter().map(|path| (*path).to_owned()).collect(),
        ..PathContext::default()
    }
}

fn rules(title: &str, paths: &[&str], ctx: &PathContext) -> Vec<&'static str> {
    let files: Vec<ChangedFile> = paths
        .iter()
        .map(|path| ChangedFile::new(*path, 1, 1))
        .collect();
    let Ok(kind) = parse_title(title) else {
        return vec!["bad-title"];
    };
    check_paths(&kind, &files, ctx)
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
}

fn all_entries() -> Vec<String> {
    HOME_WIDGET_TOOLS
        .iter()
        .map(|key| format!("crates/tools/{key}/src/lib.rs"))
        .collect()
}

const NONE: Vec<&str> = Vec::new();

#[test]
fn the_home_pr_holds_the_bundle_the_glob_the_stamper_and_the_six_pub_edits() {
    let entries = all_entries();
    let mut paths: Vec<&str> = entries.iter().map(String::as_str).collect();
    paths.extend([
        "crates/bundles/home-widgets/Cargo.toml",
        "crates/bundles/home-widgets/src/lib.rs",
        "crates/app/src/home.rs",
        "crates/app/Cargo.toml",
        "Cargo.toml",
        "Cargo.lock",
        "scripts/dioxus/early-fetch.ts",
        "scripts/dioxus/stamp-build.spec.ts",
        "docs/perf/byte-ceilings.json",
    ]);
    let pub_only: Vec<&str> = entries.iter().map(String::as_str).collect();
    assert_eq!(
        rules(HOME, &paths, &context(Some("crates/bundles/*"), &pub_only)),
        NONE
    );
}

#[test]
fn an_entry_file_with_any_other_change_is_outside() {
    // No diff read, or one that is more than the word: the file is outside.
    assert_eq!(rules(HOME, &[ENTRY], &context(None, &[])), vec!["pr-paths"]);
}

#[test]
fn only_a_default_widgets_crate_root_is_open_to_that_edit() {
    let ctx = context(None, &[ENTRY]);
    // The same crate, any other file.
    for path in [
        "crates/tools/json-formatter/src/other.rs",
        "crates/tools/json-formatter/src/lib/inner.rs",
        "crates/tools/json-formatter/Cargo.toml",
        "crates/tools/json-formatter/src/lib.rs.orig",
    ] {
        assert_eq!(rules(HOME, &[path], &ctx), vec!["pr-paths"], "{path}");
    }
    // A Tool that is no default widget, even with its file in the set.
    let other = "crates/tools/hash-generator/src/lib.rs";
    assert_eq!(
        rules(HOME, &[other], &context(None, &[other])),
        vec!["pr-paths"]
    );
    // A logic crate, a worker, another layer.
    for path in [
        "crates/logic/hash/src/lib.rs",
        "crates/workers/regex/src/lib.rs",
        "crates/ui/src/app/layout.rs",
        "crates/registry/src/storage.rs",
        "crates/platform/src/lib.rs",
        "crates/bundles/other/src/lib.rs",
        "crates/bundles/Cargo.toml",
        "scripts/dioxus/build-workers.ts",
        "scripts/dioxus/wasm-early-fetch.js",
    ] {
        // A gate file fails as mixing, any other as outside the kind.
        let want = if path == "scripts/dioxus/wasm-early-fetch.js" {
            "gate-file-mixing"
        } else {
            "pr-paths"
        };
        assert_eq!(rules(HOME, &[path], &ctx), vec![want], "{path}");
    }
}

#[test]
fn the_workspace_glob_is_open_only_as_the_one_member_added() {
    // The glob alone, or any other member, or none read.
    assert_eq!(
        rules(
            HOME,
            &["Cargo.toml"],
            &context(Some("crates/bundles/*"), &[])
        ),
        NONE
    );
    for added in [Some("crates/bundles/home-widgets"), Some("crates/ui"), None] {
        assert_eq!(
            rules(HOME, &["Cargo.toml"], &context(added, &[])),
            vec!["gate-file-mixing"],
            "{added:?}"
        );
    }
}

#[test]
fn no_other_kind_gets_the_bundle_the_glob_or_the_edit() {
    let ctx = context(Some("crates/bundles/*"), &[ENTRY]);
    let paths = [
        "crates/bundles/home-widgets/src/lib.rs",
        ENTRY,
        "scripts/dioxus/early-fetch.ts",
    ];
    for title in [
        "app(dashboard): x",
        "app(homepage): x",
        "ui(button): x",
        "registry(stamp): x",
        "bridge(home-widgets): x",
        "worker(home): x",
        "port(json-formatter): x",
        "split(home): x",
    ] {
        let found = rules(title, &paths, &ctx);
        assert!(
            found.len() >= 2,
            "{title}: the bundle and the edit must fail, got {found:?}"
        );
        assert!(
            rules(title, &["Cargo.toml"], &ctx) == vec!["gate-file-mixing"],
            "{title}: the glob is the home PR's alone"
        );
    }
}

/// The rule names six crate roots and an entry line in each. A Tool whose entry
/// moved or was renamed would leave the rule matching nothing, and the `app(home)`
/// PR could no longer make it `pub`: that surfaces here, not in that PR.
#[test]
fn each_default_widgets_crate_root_still_holds_its_entry_at_the_start_of_a_line() {
    for path in all_entries() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(&path);
        let text = std::fs::read_to_string(&file).unwrap();
        let entries = text
            .lines()
            .map(|line| line.strip_prefix("pub ").unwrap_or(line))
            .filter(|line| gates::entry_edit::is_entry_line(line))
            .count();
        assert_eq!(entries, 1, "{path}: one `fn <Name>Entry(` line");
    }
}
