//! The blocks `main`'s `ImageToBase64.tsx` builds from `imageFileToBase64`, and
//! the source it draws.

use std::rc::Rc;

use dioxus::core::Mutation;

use super::*;

fn source(name: &str, bytes: &[u8]) -> Source {
    Source::new(
        name.to_owned(),
        2048,
        "image/png".to_owned(),
        Rc::from(bytes),
        (64, 32),
        None,
    )
}

fn rows(source: &Source) -> Vec<(&'static str, Option<String>, String)> {
    blocks(source)
        .unwrap()
        .into_iter()
        .map(|block| (block.label, block.details, block.value))
        .collect()
}

#[test]
fn a_block_each_for_the_data_uri_the_base64_and_the_tag_in_that_order() {
    assert_eq!(
        rows(&source("dot.png", b"foobar")),
        [
            (
                "Data URI",
                None,
                "data:image/png;base64,Zm9vYmFy".to_owned()
            ),
            ("Base64", Some("8 chars".to_owned()), "Zm9vYmFy".to_owned()),
            (
                "HTML tag",
                None,
                r#"<img src="data:image/png;base64,Zm9vYmFy" alt="dot.png" width="64" height="32" />"#
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn the_base64_says_its_length() {
    let bytes = vec![0_u8; 1500];
    let rows = rows(&source("big.png", &bytes));
    assert_eq!(rows[1].1.as_deref(), Some("2.0 KB"));
}

#[test]
fn the_name_in_the_tag_is_escaped() {
    let rows = rows(&source(r#"a"b<c>.png"#, b"x"));
    assert!(rows[2].2.contains(r#"alt="a&quot;b&lt;c&gt;.png""#));
}

fn texts(edits: Vec<Mutation>) -> Vec<String> {
    edits
        .into_iter()
        .filter_map(|edit| match edit {
            Mutation::CreateTextNode { value, .. } => Some(value),
            _ => None,
        })
        .collect()
}

#[test]
fn the_source_says_its_name_its_size_and_the_files() {
    let mut dom = VirtualDom::new_with_props(
        |source: Rc<Source>| draw(&source),
        Rc::new(source("logo.png", b"x")),
    );
    let shown = texts(dom.rebuild_to_vec().edits);
    assert_eq!(shown, ["logo.png — 64x32 — 2.0 KB"]);
}

#[test]
fn a_source_the_browser_made_no_url_for_shows_no_image() {
    let mut dom = VirtualDom::new_with_props(
        |source: Rc<Source>| draw(&source),
        Rc::new(source("logo.png", b"x")),
    );
    let tags = dom.rebuild_to_vec().edits;
    assert!(
        !tags
            .iter()
            .any(|edit| matches!(edit, Mutation::SetAttribute { name: "src", .. }))
    );
}
