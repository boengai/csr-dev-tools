//! What a `worker(<name>)` PR may change (docs/quality/gates.md → "PR kinds",
//! ADR-0040 §8).

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title, size_warning};

fn rules(
    title: &str,
    paths: &[&str],
    added_member: Option<&str>,
) -> Result<Vec<&'static str>, gates::Finding> {
    let context = PathContext {
        added_member: added_member.map(str::to_owned),
        ..PathContext::default()
    };
    let files: Vec<ChangedFile> = paths
        .iter()
        .map(|path| ChangedFile::new(*path, 1, 0))
        .collect();
    Ok(check_paths(&parse_title(title)?, &files, &context)
        .into_iter()
        .map(|finding| finding.rule)
        .collect())
}

const NONE: Vec<&str> = Vec::new();

/// What every worker's PR changes: its crate, its variant and its row.
#[test]
fn a_worker_pr_holds_its_crate_its_variant_and_its_row() {
    let paths = [
        "Cargo.toml",
        "Cargo.lock",
        "crates/workers/bcrypt/Cargo.toml",
        "crates/workers/bcrypt/src/lib.rs",
        "crates/platform/src/workers.rs",
        "crates/platform/src/workers/folders.rs",
        "crates/app/Cargo.toml",
        "docs/perf/byte-ceilings.json",
    ];
    assert_eq!(
        rules(
            "worker(bcrypt): the bcrypt worker",
            &paths,
            Some("crates/workers/bcrypt")
        )
        .unwrap(),
        NONE
    );
}

#[test]
fn a_worker_pr_reaches_no_further_into_platform_or_another_worker() {
    assert_eq!(
        rules(
            "worker(bcrypt): x",
            &[
                "crates/platform/src/lib.rs",
                "crates/platform/src/bridges.rs",
                "crates/workers/typst/src/lib.rs",
                "crates/bridges/js/bridges.json",
                "scripts/dioxus/registry.ts",
                "pnpm-lock.yaml",
                "crates/gates/src/bytes.rs",
                ".github/workflows/dioxus.yml",
            ],
            None
        )
        .unwrap(),
        vec![
            "pr-paths",
            "pr-paths",
            "pr-paths",
            "pr-paths",
            "pr-paths",
            "pr-paths",
            "gate-file-mixing",
            "gate-file-mixing"
        ]
    );
}

/// The files the first Rust worker brings, which no later worker changes.
#[test]
fn a_rust_worker_pr_may_bring_the_worker_build() {
    let build = [
        "scripts/dioxus/build-workers.ts",
        "scripts/dioxus/build-workers.spec.ts",
        "scripts/dioxus/worker-entry.template.js",
        "package.json",
        ".gitignore",
    ];
    assert_eq!(rules("worker(bcrypt): x", &build, None).unwrap(), NONE);
    // Neither is another script in the same folder.
    assert_eq!(
        rules(
            "worker(bcrypt): x",
            &[
                "scripts/dioxus/stamp.ts",
                "scripts/dioxus/build-workers-x.ts"
            ],
            None
        )
        .unwrap(),
        vec!["pr-paths", "pr-paths"]
    );
}

/// The regex worker is JavaScript: its file and its entry in the Vite library
/// build, not the Rust worker build.
#[test]
fn the_regex_worker_pr_changes_the_bridges_package_not_the_rust_build() {
    assert_eq!(
        rules(
            "worker(regex): the regex worker",
            &[
                "crates/bridges/js/src/worker-regex.ts",
                "crates/bridges/js/src/worker-regex.spec.ts",
                "crates/bridges/js/build.ts",
                "crates/bridges/js/bridges.json",
                "crates/platform/src/workers.rs",
                "crates/platform/src/workers/folders.rs",
                ".gitignore",
                "docs/perf/byte-ceilings.json",
            ],
            None
        )
        .unwrap(),
        NONE
    );
    assert_eq!(
        rules(
            "worker(regex): x",
            &[
                "crates/bridges/js/src/codemirror.ts",
                "crates/bridges/js/src/worker-regex-extra.ts",
                "crates/bridges/js/package.json",
                "scripts/dioxus/build-workers.ts",
                "package.json",
            ],
            None
        )
        .unwrap(),
        vec!["pr-paths", "pr-paths", "pr-paths", "pr-paths", "pr-paths"]
    );
}

#[test]
fn a_rust_worker_pr_leaves_the_bridges_package_alone() {
    assert_eq!(
        rules(
            "worker(bcrypt): x",
            &[
                "crates/bridges/js/src/worker-regex.ts",
                "crates/bridges/js/build.ts"
            ],
            None
        )
        .unwrap(),
        vec!["pr-paths", "pr-paths"]
    );
}

/// The folder names file is `platform`'s and generated, so a `bridge(…)` or
/// `registry(…)` PR may not write it, and no other file beside it in `platform`
/// goes with it.
#[test]
fn the_folder_names_file_is_a_worker_prs_alone() {
    for title in ["bridge(bcrypt): x", "registry(bcrypt): x", "ui(bcrypt): x"] {
        assert_eq!(
            rules(title, &["crates/platform/src/workers/folders.rs"], None).unwrap(),
            vec!["pr-paths"],
            "{title}"
        );
    }
    assert_eq!(
        rules(
            "worker(bcrypt): x",
            &[
                "crates/platform/src/workers/folders.rs.bak",
                "crates/platform/src/workers/folders/mod.rs"
            ],
            None
        )
        .unwrap(),
        vec!["pr-paths", "pr-paths"]
    );
}

/// A worker's PR regenerates the file, so it grows with the workers and not
/// with what any one of them does.
#[test]
fn the_generated_folder_names_do_not_count_towards_the_size_warning() {
    let files = vec![
        ChangedFile::new("crates/platform/src/workers/folders.rs", 2000, 0),
        ChangedFile::new("crates/workers/bcrypt/src/lib.rs", 10, 0),
    ];
    assert_eq!(size_warning(&files), None);
}

#[test]
fn only_a_worker_pr_gets_the_worker_files() {
    for title in [
        "platform(worker): x",
        "bridge(bcrypt): x",
        "registry(bcrypt): x",
    ] {
        assert_eq!(
            rules(
                title,
                &[".gitignore", "crates/workers/bcrypt/src/lib.rs"],
                None
            )
            .unwrap(),
            vec!["pr-paths", "pr-paths"],
            "{title}"
        );
    }
    assert_eq!(
        rules("ui(bcrypt): x", &["docs/perf/byte-ceilings.json"], None).unwrap(),
        vec!["gate-file-mixing"]
    );
}
