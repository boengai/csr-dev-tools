//! The head of `crates/app/index.html` is React's (issue 307), so the stamper
//! and the router edit its tags in place. A change to React's head that a
//! `sync` brings fails here until this page follows it.

use std::collections::BTreeSet;
use std::path::Path;

const REACT: &str = include_str!("../../../index.html");
const TEMPLATE: &str = include_str!("../index.html");
const DIOXUS_TOML: &str = include_str!("../Dioxus.toml");

/// A page up to its `</head>`, without comments, each run of whitespace one space.
fn head(page: &str) -> Option<String> {
    let mut parts = page.split("<!--");
    let mut text = parts.next()?.to_owned();
    for part in parts {
        text.push_str(part.split_once("-->")?.1);
    }
    let (head, _body) = text.split_once("</head>")?;
    Some(head.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The string `Dioxus.toml` sets `key` to.
fn setting(key: &str) -> Option<&'static str> {
    DIOXUS_TOML.lines().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix(" = \"")?;
        value.strip_suffix('"')
    })
}

#[test]
fn the_head_is_reacts_with_the_title_dx_fills_in() {
    // dx puts its title where the placeholder is. Without one it adds the
    // title before `</title`, after whatever text is already there.
    let placeholder = "<title>{app_title}</title>";
    assert!(TEMPLATE.contains(placeholder));
    let title = setting("title").unwrap();
    let served = TEMPLATE.replace("{app_title}", title);

    assert_eq!(head(&served).unwrap(), head(REACT).unwrap());
}

/// The stamper finds its tags in the page's text, so it refuses a comment.
#[test]
fn the_template_holds_no_comment() {
    assert!(!TEMPLATE.contains("<!--"));
}

/// The paths on the site's own origin that `text` quotes, the home page aside.
fn site_files(text: &str) -> impl Iterator<Item = &str> {
    text.split('"')
        .map(|quoted| quoted.strip_prefix(registry::SITE_ORIGIN).unwrap_or(quoted))
        .filter(|path| path.starts_with('/') && *path != "/")
}

/// The build keeps these names: the head, the manifest and other sites' link
/// previews all name them, so none of them can carry a hash.
#[test]
fn every_file_the_head_and_the_manifest_name_ships_with_the_build() {
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join(setting("public_dir").unwrap());
    let manifest = std::fs::read_to_string(public.join("manifest.json")).unwrap();
    let head = head(TEMPLATE).unwrap();
    let named: BTreeSet<&str> = site_files(&head).chain(site_files(&manifest)).collect();

    assert!(named.contains("/favicon/favicon.ico"), "{named:?}");
    for path in named {
        let file = public.join(path.trim_start_matches('/'));
        assert!(file.is_file(), "{path} is not in {}", public.display());
    }
}
