//! The `pr-body` check against the templates in `docs/quality/pr/`
//! (`docs/quality/gates.md` → "The PR body").

use std::fs;
use std::path::{Path, PathBuf};

use gates::pr_body::{check_body, template_name};
use gates::pr_kind::Kind;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn template(name: &str) -> std::io::Result<String> {
    fs::read_to_string(root().join("docs/quality/pr").join(format!("{name}.md")))
}

fn rules(kind: &Kind, fixture: &str) -> std::io::Result<Vec<String>> {
    let body = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/pr")
            .join(fixture),
    )?;
    let name = match kind {
        Kind::Gates => "gates",
        _ => "port",
    };
    Ok(check_body(kind, &body, &template(name)?)
        .into_iter()
        .map(|f| format!("{} {}", f.rule, f.message))
        .collect())
}

fn port() -> Kind {
    Kind::Port {
        key: "hash-generator".into(),
    }
}

#[test]
fn a_filled_port_body_passes() {
    assert_eq!(
        rules(&port(), "port-filled.md").unwrap(),
        Vec::<String>::new()
    );
}

/// A PR opened before the hand check was dropped still carries the section,
/// with its boxes unticked; it passes.
#[test]
fn a_leftover_unticked_hand_check_passes() {
    assert_eq!(
        rules(&port(), "port-legacy-hand-check.md").unwrap(),
        Vec::<String>::new()
    );
}

#[test]
fn an_empty_case_mapping_fails() {
    let found = rules(&port(), "port-empty-cases.md").unwrap();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].starts_with("pr-body-cases"));
}

#[test]
fn a_missing_heading_and_an_empty_review_fail() {
    let found = rules(&Kind::Gates, "gates-missing-heading.md").unwrap();
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("pr-body-heading") && f.contains("## Proof it fires"))
    );
    assert!(found.iter().any(|f| f.starts_with("pr-body-review")));
}

/// One template per kind, and no other: the migration's `split` and `sync` are gone.
#[test]
fn every_kind_has_its_template_and_no_other_is_left() {
    let kinds = [
        port(),
        Kind::Shell {
            layout: "transformer".into(),
        },
        Kind::Foundation {
            layer: "ui".into(),
            part: "select".into(),
        },
        Kind::Gates,
        Kind::Docs,
    ];
    let mut names: Vec<String> = kinds
        .iter()
        .map(|kind| template_name(kind).to_owned())
        .collect();
    names.sort();
    let mut files: Vec<String> = fs::read_dir(root().join("docs/quality/pr"))
        .unwrap()
        .map(|entry| {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            name.strip_suffix(".md").unwrap_or(&name).to_owned()
        })
        .collect();
    files.sort();
    assert_eq!(names, files);
}

#[test]
fn every_template_names_the_shared_sections() {
    for name in ["port", "shell", "foundation", "gates", "docs"] {
        let text = template(name).unwrap();
        assert!(text.contains("\n## Automated review\n"), "{name}");
        // The merge is the hand check (ADR-0036, "Amended when the hand
        // check was dropped"), so no template asks for ticked boxes.
        assert!(!text.contains("\n## Hand check\n"), "{name}");
    }
}

#[test]
fn text_inside_an_html_comment_does_not_count() {
    let found = rules(&port(), "port-hidden-cases.md").unwrap();
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found.iter().any(|f| f.starts_with("pr-body-cases")));
    assert!(found.iter().any(|f| f.starts_with("pr-body-review")));
}

#[test]
fn a_case_row_without_its_rust_test_fails() {
    let found = rules(&port(), "port-short-row.md").unwrap();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].starts_with("pr-body-cases"));
}
