//! Every embedded font has its notice (#897, `docs/quality/gates.md` → "Font
//! notices"), with the must-fail fixtures under `fixtures/fonts`.

use std::path::{Path, PathBuf};

use gates::Finding;
use gates::font_features::{check_features, resolved_features};
use gates::font_notices::{
    NOTICE, NOTICE_DIR, check_tree, embedded_fonts, is_font_file, parse_notice,
};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/fonts")
        .join(name)
}

fn found(name: &str) -> Result<Vec<Finding>, String> {
    check_tree(&fixture(name))
}

/// Each finding's rule and where it is, with the message's start, so a case
/// shows which rule fired and on what.
fn report(findings: &[Finding]) -> Vec<(&'static str, &str)> {
    findings.iter().map(|f| (f.rule, f.at.as_str())).collect()
}

fn says(findings: &[Finding], text: &str) -> bool {
    findings
        .iter()
        .any(|finding| finding.message.contains(text))
}

#[test]
fn a_font_with_a_complete_block_and_its_text_passes() {
    assert_eq!(found("good").unwrap(), Vec::new());
}

#[test]
fn a_font_with_no_block_fails() {
    let findings = found("no-block").unwrap();
    assert_eq!(
        report(&findings),
        [("font-notice", "crates/demo/assets/Fake.ttf")]
    );
    assert!(says(&findings, "has no block"));
}

#[test]
fn a_font_with_no_notice_file_fails() {
    assert_eq!(
        report(&found("no-notice").unwrap()),
        [("font-notice", NOTICE)]
    );
}

#[test]
fn a_font_whose_bytes_changed_fails_and_leaves_its_old_block_stale() {
    let findings = found("changed").unwrap();
    assert_eq!(
        report(&findings),
        [
            ("font-notice", "crates/demo/assets/Fake.ttf"),
            ("font-notice-stale", NOTICE)
        ]
    );
    assert!(says(&findings, "another SHA-256"));
}

#[test]
fn a_block_without_its_copyright_and_source_fails() {
    let findings = found("incomplete").unwrap();
    assert_eq!(
        report(&findings),
        [("font-notice", NOTICE), ("font-notice", NOTICE)]
    );
    assert!(says(&findings, "no `Copyright`") && says(&findings, "no `Source`"));
}

#[test]
fn a_block_naming_a_text_that_is_not_beside_it_fails() {
    let findings = found("missing-text").unwrap();
    assert_eq!(report(&findings), [("font-notice", NOTICE)]);
    assert!(says(&findings, "names Absent.txt"));
}

#[test]
fn a_block_naming_a_folder_as_its_text_fails() {
    let findings = found("text-is-folder").unwrap();
    assert_eq!(report(&findings), [("font-notice", NOTICE)]);
    assert!(says(&findings, "names Folder.txt"));
}

#[test]
fn indented_lines_after_a_heading_do_not_complete_the_block_above_it() {
    let sha = "f".repeat(64);
    let text = format!(
        "A.ttf\n    Name: A\nSee also\n    Version: 1\n    Copyright: c\n    Licence: l\n    Texts: T.txt\n    Source: https://x\n    SHA-256: {sha}\n"
    );
    let fonts = std::collections::BTreeMap::from([("a/A.ttf".to_owned(), sha)]);
    let texts = std::collections::BTreeMap::from([("T.txt".to_owned(), 1)]);
    let findings = gates::font_notices::check(&parse_notice(&text), &fonts, &texts);
    assert!(says(&findings, "A.ttf has no `Version`"), "{findings:?}");
}

#[test]
fn a_block_for_a_font_that_is_not_embedded_is_stale() {
    let findings = found("stale").unwrap();
    assert_eq!(report(&findings), [("font-notice-stale", NOTICE)]);
    assert!(says(&findings, "Gone.ttf"));
}

#[test]
fn a_malformed_hash_and_a_source_that_is_no_url_fail() {
    let findings = found("bad-fields").unwrap();
    assert!(says(&findings, "not 64 lowercase hex digits"));
    assert!(says(&findings, "Source is not a URL"));
}

/// Only the gates crate's own fixtures are left out of the search.
#[test]
fn a_font_in_a_folder_called_fixtures_is_still_searched() {
    let findings = found("fixtures-folder").unwrap();
    assert_eq!(
        report(&findings),
        [("font-notice", "crates/demo/fixtures/Other.ttf")]
    );
}

#[test]
fn a_notice_is_read_as_blocks_of_a_font_file_and_its_fields() {
    let text =
        "Intro\n\nA.ttf\n    Name: A\n    Source: https://x\nnot a font\nB.otf\n    Name:  B  \n";
    let blocks = parse_notice(text);
    assert_eq!(
        blocks
            .iter()
            .map(|b| (b.file.as_str(), b.line))
            .collect::<Vec<_>>(),
        [("A.ttf", 3), ("B.otf", 7)]
    );
    assert!(is_font_file("Dir/Face.WOFF2") && !is_font_file("Face.txt") && !is_font_file("ttf"));
}

#[test]
fn the_repository_has_a_notice_for_every_embedded_font() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // Nothing passes by finding no font.
    assert!(!embedded_fonts(&root).unwrap().is_empty());
    let findings = check_tree(&root).unwrap();
    let report: Vec<String> = findings.iter().map(ToString::to_string).collect();
    assert!(report.is_empty(), "{}", report.join("\n"));
}

/// The notice is only worth anything if the Dioxus build serves it: `dx`
/// copies `public_dir`, so the notice's folder must be in it.
#[test]
fn the_notice_is_in_the_folder_the_dioxus_build_serves() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = std::fs::read_to_string(root.join("crates/app/Dioxus.toml")).unwrap();
    let public: toml::Table = config.parse().unwrap();
    let dir = public["application"]["public_dir"].as_str().unwrap();
    let served = root.join("crates/app").join(dir).canonicalize().unwrap();
    assert_eq!(served, root.join("public").canonicalize().unwrap());
    assert!(NOTICE.starts_with("public/") && NOTICE_DIR.starts_with("public/"));
}

#[test]
fn a_dependency_feature_that_embeds_fonts_fails() {
    let on = |package: &str, feature: &str| vec![(package.to_owned(), vec![feature.to_owned()])];
    assert_eq!(
        report(&check_features(&on("typst-assets", "fonts"))),
        [("font-feature", "typst-assets")]
    );
    assert_eq!(
        report(&check_features(&on("hayro-interpret", "embed-fonts"))),
        [("font-feature", "hayro-interpret")]
    );
    // The same name on another package, and another feature, are not it.
    assert_eq!(check_features(&on("typst-assets", "other")), Vec::new());
    assert_eq!(check_features(&on("other", "fonts")), Vec::new());
}

#[test]
fn no_dependency_of_the_workspace_embeds_fonts_of_its_own() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let enabled = resolved_features(&root).unwrap();
    // Nothing passes by resolving nothing.
    assert!(enabled.iter().any(|(name, _)| name == "typst-assets"));
    let findings = check_features(&enabled);
    let report: Vec<String> = findings.iter().map(ToString::to_string).collect();
    assert!(report.is_empty(), "{}", report.join("\n"));
}
