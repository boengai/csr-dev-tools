//! What the path check needs beyond file names: the member a foundation PR
//! adds to the root manifest, and where a sync PR comes from.

use gates::pr_kind::{ChangedFile, Kind, PathContext, check_paths, parse_title};
use gates::pr_source::{added_member, check_sync_source, skips_mutants};

const BASE: &str = r#"[workspace]
resolver = "3"
members = [
  "crates/gates",
  "crates/logic/*",
]

[workspace.lints.clippy]
unwrap_used = "deny"
"#;

fn rules(
    title: &str,
    path: &str,
    added: Option<&str>,
) -> Result<Vec<&'static str>, gates::Finding> {
    let context = PathContext {
        added_member: added.map(str::to_owned),
        ..PathContext::default()
    };
    Ok(check_paths(
        &parse_title(title)?,
        &[ChangedFile::new(path, 1, 0)],
        &context,
    )
    .into_iter()
    .map(|f| f.rule)
    .collect())
}

#[test]
fn only_a_new_member_line_is_read_as_an_added_member() {
    let head = BASE.replace(
        "  \"crates/logic/*\",\n",
        "  \"crates/logic/*\",\n  \"crates/ui\",\n",
    );
    assert_eq!(added_member(BASE, &head), Some("crates/ui".to_owned()));
    let also_lints = head.replace("\"deny\"", "\"allow\"");
    assert_eq!(added_member(BASE, &also_lints), None);
    let two = head.replace(
        "  \"crates/ui\",\n",
        "  \"crates/ui\",\n  \"crates/platform\",\n",
    );
    assert_eq!(added_member(BASE, &two), None);
    assert_eq!(added_member(BASE, BASE), None);

    // One member dropped and another listed twice has the count of an addition.
    let swapped = BASE.replace(
        "  \"crates/logic/*\",\n",
        "  \"crates/ui\",\n  \"crates/ui\",\n",
    );
    assert_eq!(added_member(BASE, &swapped), None);
    let dropped_and_doubled = BASE
        .replace("  \"crates/gates\",\n", "  \"crates/logic/*\",\n")
        .replace(
            "  \"crates/logic/*\",\n  \"crates/logic/*\",\n",
            "  \"crates/logic/*\",\n  \"crates/logic/*\",\n  \"crates/ui\",\n",
        );
    assert_eq!(added_member(BASE, &dropped_and_doubled), None);
    // The added member is found wherever it is listed, and the others keep their order.
    let first = BASE.replace(
        "  \"crates/gates\",\n",
        "  \"crates/ui\",\n  \"crates/gates\",\n",
    );
    assert_eq!(added_member(BASE, &first), Some("crates/ui".to_owned()));
    let reordered = BASE.replace(
        "  \"crates/gates\",\n  \"crates/logic/*\",\n",
        "  \"crates/logic/*\",\n  \"crates/gates\",\n  \"crates/ui\",\n",
    );
    assert_eq!(added_member(BASE, &reordered), None);
}

#[test]
fn a_foundation_pr_may_add_its_own_crate_to_the_workspace() {
    assert_eq!(
        rules("ui(button): x", "Cargo.toml", Some("crates/ui")).unwrap(),
        Vec::<&str>::new()
    );
    assert_eq!(
        rules("ui(button): x", "Cargo.toml", None).unwrap(),
        vec!["gate-file-mixing"]
    );
    assert_eq!(
        rules("platform(files): x", "Cargo.toml", Some("crates/ui")).unwrap(),
        vec!["gate-file-mixing"]
    );
    assert_eq!(
        rules("port(hash-generator): x", "Cargo.toml", Some("crates/ui")).unwrap(),
        vec!["gate-file-mixing"]
    );
}

#[test]
fn a_sync_comes_from_main_or_brings_main_commits() {
    // Straight from main, as a conflict-free sync is opened. This holds by the
    // branch name alone.
    assert_eq!(check_sync_source(&Kind::Sync, "main", false), None);
    // From a branch that merges main into develop, to resolve conflicts.
    assert_eq!(
        check_sync_source(&Kind::Sync, "sync/main-into-develop", true),
        None
    );
    // A topic branch that only borrows the title, even once develop holds
    // main's tip: it brings no main commit develop lacks.
    assert_eq!(
        check_sync_source(&Kind::Sync, "my-topic", false).map(|f| f.rule),
        Some("pr-kind")
    );
    assert_eq!(check_sync_source(&Kind::Docs, "my-topic", false), None);
}

#[test]
fn only_a_sync_that_merges_main_skips_mutants() {
    // The exemption needs both the title's kind and a real merge of main.
    assert!(skips_mutants(&Kind::Sync, true));
    // A topic branch that borrows the title brings no main commit.
    assert!(!skips_mutants(&Kind::Sync, false));
    // A merge of main under any other title is judged like any PR.
    assert!(!skips_mutants(&Kind::Gates, true));
    assert!(!skips_mutants(&Kind::Docs, true));
    assert!(!skips_mutants(
        &Kind::Split {
            name: "formatter".to_owned()
        },
        true
    ));
    assert!(!skips_mutants(
        &Kind::Port {
            key: "hash-generator".to_owned()
        },
        true
    ));
}
