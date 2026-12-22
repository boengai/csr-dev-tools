//! [`NotoEmoji`], `main`'s `NotoEmoji.tsx`: an animated Noto emoji. `main`
//! fetched them from Google's font CDN at 512 px; they are files of the site
//! now, scaled to the size they are shown at, twice over, and served as hashed
//! `asset!()` files (issue #1204, `crates/ui/assets/emoji/README.md`).

use dioxus::prelude::*;

// dx 0.7.10 decodes every file named `.webp` that an `asset!()` gives (it picks the image options by the lowercase
// extension) and writes it again, which keeps the first frame of an animation and drops the rest. A file with another
// spelling of the extension is copied as it is, and hashed, so the animation is served as made. Browsers decide an
// image by its bytes, and the host maps `.WEBP` to `image/webp` as it does `.webp`.
/// The flying saucer, 400 px: its largest size, 200 px, at twice the density.
static FLYING_SAUCER: Asset = asset!("/assets/emoji/flying-saucer.WEBP", AssetOptions::builder());
/// The robot, 240 px: 120 px at twice the density.
static ROBOT: Asset = asset!("/assets/emoji/robot.WEBP", AssetOptions::builder());
/// The thinking face, 80 px: 40 px at twice the density.
static THINKING_FACE: Asset = asset!("/assets/emoji/thinking-face.WEBP", AssetOptions::builder());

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
    fn asset(self) -> &'static Asset {
        match self {
            Self::FlyingSaucer => &FLYING_SAUCER,
            Self::Robot => &ROBOT,
            Self::ThinkingFace => &THINKING_FACE,
        }
    }

    /// Where the site serves its file: `/assets/<name>-dxh<hash>.WEBP`. The
    /// name is the bundled path itself, which skips the resolution `Asset`'s
    /// `Display` does for a bundle served from a base path (the site is not)
    /// and the code it brings into the main module.
    fn url(self) -> String {
        format!("/assets/{}", self.asset().bundled().bundled_path())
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

/// A square `size` pixels wide. The file holds the animation at twice the
/// largest size the emoji is shown at, so a `size` past that shows it soft.
#[component]
pub fn NotoEmoji(emoji: Emoji, size: u32) -> Element {
    rsx! {
        picture { class: "shrink-0",
            img {
                alt: emoji.name(),
                height: "{size}",
                src: emoji.url(),
                width: "{size}",
            }
        }
    }
}

#[cfg(test)]
mod tests;
