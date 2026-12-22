use dioxus::core::AttributeValue;

use super::*;
use crate::test_support::{attributes, text};

const ALL: [(Emoji, &str, usize); 3] = [
    (Emoji::FlyingSaucer, "flying-saucer", 133),
    (Emoji::Robot, "robot", 72),
    (Emoji::ThinkingFace, "thinking-face", 60),
];

/// How many times `chunk` starts a RIFF chunk of the file: a WebP animation
/// has one `ANMF` for each frame.
fn chunks(bytes: &[u8], chunk: [u8; 4]) -> usize {
    let mut at = 12;
    let mut found = 0;
    while at + 8 <= bytes.len() {
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]]);
        found += usize::from(bytes[at..at + 4] == chunk);
        at += 8 + size as usize + (size as usize & 1);
    }
    found
}

#[test]
fn the_thinking_face_is_the_image_main_names_thinking_face() {
    fn app() -> Element {
        rsx! {
            NotoEmoji { emoji: Emoji::ThinkingFace, size: 40 }
        }
    }
    let set = attributes(app);
    assert_eq!(set.get("alt"), Some(&text("thinking-face")));
    assert_eq!(set.get("width"), Some(&text("40")));
    assert_eq!(set.get("height"), Some(&text("40")));
    let Some(AttributeValue::Text(src)) = set.get("src") else {
        panic!("the image has no src");
    };
    assert!(
        src.starts_with("/assets/"),
        "{src} is not a file of the site"
    );
}

#[test]
fn each_emoji_is_its_own_file_of_the_site_not_a_third_party_url() {
    let mut sources = Vec::new();
    for (emoji, name, _) in ALL {
        assert!(
            emoji.url().starts_with("/assets/"),
            "{name}: {}",
            emoji.url()
        );
        let source = emoji.asset().resolve();
        let file = source.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(file, format!("{name}.WEBP"), "{name}");
        sources.push(source);
    }
    sources.sort();
    sources.dedup();
    assert_eq!(sources.len(), 3, "three emoji, three files");
}

/// Every frame of Google's animation is in the file, so it moves: a still
/// would be one `ANMF` or none.
#[test]
fn each_file_is_an_animated_webp_with_every_frame_of_its_source() {
    for (emoji, name, frames) in ALL {
        let bytes = std::fs::read(emoji.asset().resolve()).unwrap();
        assert_eq!(&bytes[..4], b"RIFF", "{name}");
        assert_eq!(&bytes[8..12], b"WEBP", "{name}");
        assert_eq!(chunks(&bytes, *b"ANIM"), 1, "{name}: no animation header");
        assert_eq!(chunks(&bytes, *b"ANMF"), frames, "{name}: frames");
    }
}
