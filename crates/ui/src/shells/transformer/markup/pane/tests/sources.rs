//! Markup reaches the page through one function, and only as sanitised markup.

use std::fs;
use std::path::{Path, PathBuf};

/// Every `.rs` file under `dir`, `target` directories and the gates' own
/// fixtures left out.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "target" && name != "node_modules" && name != "gates" {
                sources(&path, found);
            }
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// The files outside the tests whose text holds `needle`, relative to the
/// workspace's `crates`.
fn users_of(needle: &str) -> Vec<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    sources(&crates, &mut found);
    assert!(found.len() > 100, "the walk found {} files", found.len());
    let mut users: Vec<String> = found
        .iter()
        .filter(|path| {
            !path
                .components()
                .any(|part| part.as_os_str() == "tests" || part.as_os_str() == "tests.rs")
        })
        .filter(|path| fs::read_to_string(path).is_ok_and(|text| text.contains(needle)))
        .filter_map(|path| path.strip_prefix(&crates).ok())
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .collect();
    users.sort();
    users
}

/// Markup is written into the page by `Shadow::set_html`, and the pane's
/// `Shown` is the one caller. It takes a `SanitizedMarkup`, which can be made
/// only by the bridge's facades, so what it writes is sanitised. A second
/// caller would be a way around that, so it fails this test and needs a review
/// of its own. `platform`'s own file is the call that forwards it. The tests,
/// which name the call to look for it, are left out.
#[test]
fn only_the_pane_writes_markup_into_the_page() {
    assert_eq!(
        users_of(&[".set", "html("].join("_")),
        [
            "platform/src/shadow.rs",
            "ui/src/shells/transformer/markup/shadow.rs"
        ],
        "markup is written into the page by the markup pane and nothing else"
    );
}

/// Markup is no longer written as the light DOM's inner HTML: a `<style>` in
/// it would style the page. Nothing uses the attribute.
#[test]
fn nothing_writes_inner_html_into_the_page_itself() {
    assert_eq!(
        users_of(&["dangerous", "inner", "html"].join("_")),
        Vec::<String>::new()
    );
}
