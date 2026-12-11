//! The README changes in a `docs` PR, and in no other kind
//! (`docs/quality/gates.md` → "PR kinds"): the cutover rewrites it, and a path no
//! kind allowed left it no way to change.

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title};

fn rules(title: &str, paths: &[&str]) -> Result<Vec<&'static str>, gates::Finding> {
    let kind = parse_title(title)?;
    let files: Vec<ChangedFile> = paths.iter().map(|p| ChangedFile::new(*p, 1, 0)).collect();
    Ok(check_paths(&kind, &files, &PathContext::default())
        .into_iter()
        .map(|f| f.rule)
        .collect())
}

#[test]
fn a_docs_pr_may_change_the_readme() {
    let none: Vec<&str> = Vec::new();
    assert_eq!(
        rules(
            "docs: x",
            &["README.md", "CLAUDE.md", "docs/ux/README.md", "CONTEXT.md"]
        )
        .unwrap(),
        none
    );
}

#[test]
fn only_the_root_readme_counts() {
    // The README of a crate is a gate file of its own, which a docs PR still may not change.
    assert_eq!(
        rules("docs: x", &["crates/logic/README.md"]).unwrap(),
        vec!["gate-file-mixing"]
    );
    assert_eq!(
        rules("docs: x", &["crates/app/README.md"]).unwrap(),
        vec!["pr-paths"]
    );
}

#[test]
fn no_other_kind_may_change_the_readme() {
    for title in [
        "gates: x",
        "port(hash-generator): x",
        "registry(storage): x",
        "ui(button): x",
        "split(pdf): x",
    ] {
        assert_eq!(
            rules(title, &["README.md"]).unwrap(),
            vec!["pr-paths"],
            "{title}"
        );
    }
}
