//! The SVG of the preview and of its download, built as text from what the
//! person typed, so every piece of it that is not ours is escaped.

use logic_aspect_ratio::to_js_string;
use logic_url_codec::encode_component;

use super::Placeholder;
use super::font::{FITS, SHRINKS, SMALLEST};

/// The width of a character as a share of the size of the font, which is how
/// wide the SVG's text is taken to be (the browser lays it out itself).
const CHARACTER: f64 = 0.6;

/// `escapeXml`: the five characters XML gives a meaning to.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// `estimateSvgFontSize`: an eighth of the shorter side, made one smaller while
/// the text, taken to be a character wide for each of its UTF-16 units, is
/// wider than the share of the width it may take, and never below 10.
fn font_size(text: &str, width: u32, height: u32) -> f64 {
    let units = u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX);
    let mut size = f64::from(width.min(height)) / 8.0;
    for _ in 0..SHRINKS {
        let too_wide = size * CHARACTER * f64::from(units) > f64::from(width) * FITS;
        if !too_wide || size <= SMALLEST {
            break;
        }
        size -= 1.0;
    }
    size.max(SMALLEST)
}

impl Placeholder {
    /// `generatePlaceholderSvg`.
    pub fn svg(&self) -> String {
        let (width, height) = (self.width, self.height);
        let text = self.display_text();
        let size = to_js_string(font_size(&text, width, height));
        [
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
            ),
            format!(
                r#"  <rect width="100%" height="100%" fill="{}" />"#,
                escape(&self.bg_color)
            ),
            format!(
                r#"  <text x="50%" y="50%" text-anchor="middle" dominant-baseline="middle" font-family="sans-serif" font-weight="bold" font-size="{size}" fill="{}">{}</text>"#,
                escape(&self.text_color),
                escape(&text)
            ),
            "</svg>".to_owned(),
        ]
        .join("\n")
    }

    /// The preview's source: the SVG as a data URL, written as
    /// `encodeURIComponent` writes it.
    pub fn data_url(&self) -> String {
        format!("data:image/svg+xml,{}", encode_component(&self.svg()))
    }
}
