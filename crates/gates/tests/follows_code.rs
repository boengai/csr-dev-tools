//! Files that follow any code change: the path check lets every kind but
//! `docs` change them (`docs/quality/gates.md` → "PR kinds").

use gates::pr_kind::{ChangedFile, PathContext, check_paths, parse_title, size_warning};

fn rules(title: &str, paths: &[&str]) -> Result<Vec<&'static str>, gates::Finding> {
    let kind = parse_title(title)?;
    let files: Vec<ChangedFile> = paths.iter().map(|p| ChangedFile::new(*p, 1, 0)).collect();
    Ok(check_paths(&kind, &files, &PathContext::default())
        .into_iter()
        .map(|f| f.rule)
        .collect())
}

#[test]
fn the_generated_stylesheet_changes_with_code_in_any_kind_but_docs() {
    // Tailwind reads class names from every `.rs` file under crates/, so any
    // PR that adds one regenerates the stylesheet.
    let stylesheet = "crates/ui/assets/stylesheet.css";
    for (title, code) in [
        (
            "port(hash-generator): x",
            "crates/tools/hash-generator/src/lib.rs",
        ),
        ("split(hash): x", "crates/logic/hash/src/lib.rs"),
        ("app(router): x", "crates/app/src/main.rs"),
        ("logic(hash): x", "crates/logic/hash/src/lib.rs"),
        ("gates: x", "crates/gates/src/lib.rs"),
    ] {
        assert!(
            rules(title, &[code, stylesheet]).unwrap().is_empty(),
            "{title}"
        );
    }
    assert_eq!(
        rules("docs: x", &["docs/ux/README.md", stylesheet]).unwrap(),
        vec!["pr-paths"]
    );
}

#[test]
fn the_size_warning_does_not_count_the_generated_stylesheet() {
    let file = ChangedFile::new("crates/ui/assets/stylesheet.css", 5000, 0);
    assert_eq!(size_warning(&[file]), None);
}
