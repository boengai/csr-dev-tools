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

#[test]
fn the_notice_of_an_embedded_font_changes_with_the_font_in_any_kind_but_docs() {
    // The font notices check wants a font's block in the same PR as the font.
    let notice = "public/licenses/fonts/NOTICE.txt";
    let text = "public/licenses/fonts/GUST-FONT-LICENSE.txt";
    for (title, code) in [
        ("split(pdf): x", "crates/logic/pdf/assets/fonts/A.otf"),
        ("logic(pdf): x", "crates/logic/pdf/src/fonts.rs"),
        ("worker(typst): x", "crates/workers/typst/src/lib.rs"),
        ("gates: x", "crates/gates/src/lib.rs"),
    ] {
        assert!(
            rules(title, &[code, notice, text]).unwrap().is_empty(),
            "{title}"
        );
    }
    assert_eq!(
        rules("docs: x", &["docs/ux/README.md", notice]).unwrap(),
        vec!["pr-paths"]
    );
    // Not the rest of `public/`, nor a page or script in the notice's folder,
    // which the Dioxus build serves as it is.
    for other in [
        "public/robots.txt",
        "public/licenses/fonts/index.html",
        "public/licenses/fonts/run.js",
    ] {
        assert_eq!(
            rules("logic(pdf): x", &["crates/logic/pdf/src/fonts.rs", other]).unwrap(),
            vec!["pr-paths"],
            "{other}"
        );
    }
}
