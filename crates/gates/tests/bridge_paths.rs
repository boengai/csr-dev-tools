//! What a `bridge(<name>)` PR may change (docs/quality/gates.md → "PR kinds").

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};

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

/// Everything the first bridge (#109) has to change.
#[test]
fn a_bridge_pr_holds_all_a_bridge_needs() {
    let paths = [
        "Cargo.toml",
        "Cargo.lock",
        "pnpm-lock.yaml",
        "crates/bridges/Cargo.toml",
        "crates/bridges/src/lib.rs",
        "crates/bridges/js/package.json",
        "crates/bridges/js/bridges.json",
        "crates/bridges/js/src/codemirror.ts",
        "crates/platform/src/bridges.rs",
        "crates/app/Cargo.toml",
        "docs/perf/byte-ceilings.json",
    ];
    assert_eq!(
        rules(
            "bridge(codemirror): the CodeMirror bridge",
            &paths,
            Some("crates/bridges")
        )
        .unwrap(),
        Vec::<&str>::new()
    );
}

#[test]
fn a_bridge_pr_reaches_no_further_into_platform_or_the_workspace() {
    assert_eq!(
        rules(
            "bridge(codemirror): x",
            &[
                "crates/platform/src/lib.rs",
                "crates/platform/Cargo.toml",
                "pnpm-workspace.yaml",
                "package.json",
                ".gitignore",
                "crates/gates/src/bridge_outputs.rs",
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
            "gate-file-mixing",
            "gate-file-mixing"
        ]
    );
}

#[test]
fn only_a_bridge_pr_gets_the_bridges_files() {
    for title in ["ui(codemirror): x", "registry(codemirror): x"] {
        assert_eq!(
            rules(
                title,
                &["pnpm-lock.yaml", "docs/perf/byte-ceilings.json"],
                None
            )
            .unwrap(),
            vec!["pr-paths", "gate-file-mixing"],
            "{title}"
        );
    }
}
