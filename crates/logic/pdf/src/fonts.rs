use typst::foundations::Bytes;
use typst::text::{Font, FontBook};

/// Bundled font bytes, baked into the crate via `include_bytes!`.
///
/// Order matters: index in this array == font index referenced by the
/// Typst `World::font(index)` lookup.
///
/// Only the families named in `preamble.rs` are bundled. Every font here
/// adds its full size to `pdf_bg.wasm`, which must stay under Cloudflare
/// Pages' 25 MiB per-file limit. Inter and `NewCMMath` were dropped: nothing
/// selects Inter, and math mode is unreachable (`md_to_typst` escapes `$`
/// and never enables pulldown-cmark math; the HTML path goes through
/// Markdown first).
///
/// Every font here is redistributed with the site, so each needs its entry in
/// `public/licenses/fonts/NOTICE.txt`, beside its licence text.
const FONT_DATA: &[&[u8]] = &[
    // New Computer Modern — default serif. The upright face is the Book weight
    // of release 8.1.1 (GUST Font License): the Regular file of 8.0.0 and later
    // is GPL. Do not move these files to a newer release without reading each
    // file's licence (#1008).
    include_bytes!("../assets/fonts/NewCM10-Book.otf"),
    include_bytes!("../assets/fonts/NewCM10-Bold.otf"),
    include_bytes!("../assets/fonts/NewCM10-Italic.otf"),
    // JetBrains Mono — monospace for code
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Italic.ttf"),
];

pub(crate) struct Fonts {
    pub(crate) book: FontBook,
    pub(crate) fonts: Vec<Font>,
}

impl Fonts {
    pub(crate) fn load() -> Self {
        let mut book = FontBook::new();
        let mut fonts = Vec::with_capacity(FONT_DATA.len());

        for bytes in FONT_DATA {
            let data = Bytes::new(*bytes);
            if let Some(font) = Font::new(data, 0) {
                book.push(font.info().clone());
                fonts.push(font);
            }
        }

        Self { book, fonts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_font_parses() {
        let fonts = Fonts::load();
        assert_eq!(fonts.fonts.len(), FONT_DATA.len());
        let families: Vec<_> = fonts
            .book
            .families()
            .map(|(name, _)| name.to_string())
            .collect();
        assert!(
            families.iter().any(|f| f == "New Computer Modern"),
            "{families:?}"
        );
        assert!(
            families.iter().any(|f| f == "JetBrains Mono"),
            "{families:?}"
        );
    }
}
