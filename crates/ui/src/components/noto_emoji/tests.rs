use super::*;
use crate::test_support::{attributes, text};

#[test]
fn the_thinking_face_is_the_image_main_names_thinking_face() {
    fn app() -> Element {
        rsx! {
            NotoEmoji { emoji: Emoji::ThinkingFace, size: 40 }
        }
    }
    let set = attributes(app);
    assert_eq!(set.get("alt"), Some(&text("thinking-face")));
    assert_eq!(
        set.get("src"),
        Some(&text(
            "https://fonts.gstatic.com/s/e/notoemoji/latest/1f914/512.gif"
        ))
    );
    assert_eq!(set.get("width"), Some(&text("40")));
}
