//! What the build needs of `crates/app/index.html`, the one source of the
//! site's head: the stamper and the router edit its tags in place.

use std::collections::BTreeSet;
use std::path::Path;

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
fn dx_fills_the_title_into_the_template() {
    // dx puts its title where the placeholder is. Without one it adds the
    // title before `</title`, after whatever text is already there.
    assert_eq!(TEMPLATE.matches("<title>{app_title}</title>").count(), 1);
    assert!(setting("title").is_some_and(|title| !title.is_empty()));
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

/// The value of attribute `name` in one tag, written as `name="value"`.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let rest = tag.split_once(&format!(" {name}=\""))?.1;
    Some(rest.split_once('"')?.0)
}

/// The width and height a PNG file's header (IHDR) states.
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let number = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    bytes
        .starts_with(b"\x89PNG\r\n\x1a\n")
        .then_some((number(16)?, number(20)?))
}

/// A size the head declares is the size the file has, or a browser picks an
/// icon by a size it does not have. The touch icon is what iOS puts on the
/// home screen, so it has to be linked, not guessed.
#[test]
fn the_icon_links_declare_the_sizes_their_files_have() {
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join(setting("public_dir").unwrap());
    let head = head(TEMPLATE).unwrap();
    let mut sized = BTreeSet::new();
    let mut touch = 0;
    for tag in head.split("<link").skip(1) {
        let tag = tag.split_once("/>").unwrap().0;
        let rel = attribute(tag, "rel").unwrap();
        if rel == "apple-touch-icon" {
            touch += 1;
        } else if rel != "icon" {
            continue;
        }
        let href = attribute(tag, "href").unwrap();
        let Some(declared) = attribute(tag, "sizes") else {
            continue;
        };
        let file = std::fs::read(public.join(href.trim_start_matches('/'))).unwrap();
        let (width, height) = png_size(&file).unwrap_or_else(|| panic!("{href} is not a PNG"));
        assert_eq!(declared, format!("{width}x{height}"), "{href}");
        sized.insert(href.to_owned());
    }
    assert_eq!(touch, 1, "one apple-touch-icon link");
    assert!(sized.contains("/favicon/apple-touch-icon.png"), "{sized:?}");
}
