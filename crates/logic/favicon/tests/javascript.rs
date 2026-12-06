//! The differential test: the sizes, the link tags and the letterbox of every
//! size against what `main`'s Favicon Generator (`utils/favicon.ts`) answered in
//! Node, over `javascript/corpus.json`. `javascript/corpus.mjs` writes the
//! corpus, with each function as `main` has it. It covers images from 0 to
//! 65535 pixels on a side, wide, tall, tiny and with no size at all, and 150
//! seeded random sizes, against each of the six favicons.

use logic_favicon::{FAVICON_SIZES, FaviconSize, Rel, letterbox, link_tags};
use serde::Deserialize;

#[derive(Deserialize)]
struct Target {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Deserialize)]
struct Boxed {
    width: u32,
    height: u32,
    size: String,
    target: Option<Target>,
}

#[derive(Deserialize)]
struct Size {
    width: u32,
    height: u32,
    name: String,
    rel: String,
}

#[derive(Deserialize)]
struct Corpus {
    boxes: Vec<Boxed>,
    #[serde(rename = "linkTags")]
    link_tags: String,
    sizes: Vec<Size>,
}

fn corpus() -> Result<Corpus, serde_json::Error> {
    serde_json::from_str(include_str!("javascript/corpus.json"))
}

fn size(caption: &str) -> Option<FaviconSize> {
    FAVICON_SIZES
        .iter()
        .find(|size| size.caption() == caption)
        .copied()
}

#[test]
fn the_sizes_are_main_s_in_its_order() {
    let javascript = corpus().unwrap().sizes;
    assert_eq!(javascript.len(), FAVICON_SIZES.len());
    for (ours, theirs) in FAVICON_SIZES.iter().zip(&javascript) {
        assert_eq!((ours.width, ours.height), (theirs.width, theirs.height));
        assert_eq!(ours.name, theirs.name);
        let rel = match ours.rel {
            Rel::Icon => "icon",
            Rel::AppleTouchIcon => "apple-touch-icon",
        };
        assert_eq!(rel, theirs.rel);
    }
}

#[test]
fn the_link_tags_are_main_s() {
    assert_eq!(link_tags(), corpus().unwrap().link_tags);
}

#[test]
fn every_letterbox_is_main_s_to_the_last_bit() {
    let corpus = corpus().unwrap();
    assert!(corpus.boxes.len() > 1000);
    for case in corpus.boxes {
        let ours = letterbox((case.width, case.height), size(&case.size).unwrap())
            .map(|b| [b.x, b.y, b.width, b.height].map(f64::to_bits));
        let theirs = case
            .target
            .map(|t| [t.x, t.y, t.width, t.height].map(f64::to_bits));
        assert_eq!(
            ours, theirs,
            "{}x{} in {}",
            case.width, case.height, case.size
        );
    }
}
