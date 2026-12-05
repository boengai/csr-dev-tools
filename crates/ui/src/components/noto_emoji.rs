//! [`NotoEmoji`], `main`'s `NotoEmoji.tsx`: an animated Noto emoji from
//! Google's font CDN, the same images from the same place as on `main`
//! (`docs/ux/parity.md` → "The reference").

use dioxus::prelude::*;

/// The emoji a page shows. Each Tool that shows another adds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emoji {
    /// What a Tool's page shows while the Tool loads.
    FlyingSaucer,
    /// What a batch of files shows while it is processed.
    Robot,
    /// What Color Converter shows beside a format that has no color yet.
    ThinkingFace,
}

impl Emoji {
    fn code_point(self) -> &'static str {
        match self {
            Self::FlyingSaucer => "1f6f8",
            Self::Robot => "1f916",
            Self::ThinkingFace => "1f914",
        }
    }

    /// Its `alt`, the name `main` gives it.
    fn name(self) -> &'static str {
        match self {
            Self::FlyingSaucer => "flying-saucer",
            Self::Robot => "robot",
            Self::ThinkingFace => "thinking-face",
        }
    }
}

/// A square `size` pixels wide: WebP where the browser takes it, else GIF.
#[component]
pub fn NotoEmoji(emoji: Emoji, size: u32) -> Element {
    let base = format!(
        "https://fonts.gstatic.com/s/e/notoemoji/latest/{}/512",
        emoji.code_point()
    );
    rsx! {
        picture { class: "shrink-0",
            source { "srcset": "{base}.webp", r#type: "image/webp" }
            img {
                alt: emoji.name(),
                height: "{size}",
                src: "{base}.gif",
                width: "{size}",
            }
        }
    }
}

#[cfg(test)]
mod tests;
