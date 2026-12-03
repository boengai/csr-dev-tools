//! Placeholder Image Generator's maths: `main`'s `src/utils/placeholder-image.ts`
//! (the sizes to pick from, the SVG, the size of the font) and what the Tool
//! does with its boxes before it draws (`toPlaceholderOptions`, `toPickerHex`).
//! Nothing here draws: the canvas is the browser's, and reaches a PNG through
//! `platform`, so the font size is asked of a function that measures text.

mod font;
mod svg;

use logic_aspect_ratio::{round, to_number, trim_js};

pub use font::{canvas_font_size, css_font};
pub use svg::svg_data_url;

/// The most pixels a side may have: a canvas past it is more than the browser
/// can be asked for.
pub const MAX_DIMENSION: u32 = 4096;

/// A size to pick, `main`'s `PLACEHOLDER_PRESETS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
}

pub const PRESETS: [Preset; 5] = [
    Preset {
        label: "Thumbnail",
        width: 150,
        height: 150,
    },
    Preset {
        label: "Avatar",
        width: 200,
        height: 200,
    },
    Preset {
        label: "Card",
        width: 300,
        height: 200,
    },
    Preset {
        label: "Banner",
        width: 1200,
        height: 630,
    },
    Preset {
        label: "Hero",
        width: 1920,
        height: 1080,
    },
];

/// The boxes as they are held, which are all text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fields<'a> {
    pub width: &'a str,
    pub height: &'a str,
    pub bg_color: &'a str,
    pub text: &'a str,
    pub text_color: &'a str,
}

/// An image the boxes ask for, `main`'s `PlaceholderOptions`: a size inside the
/// limit, two colours that are hex and the text, which may be none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placeholder {
    pub width: u32,
    pub height: u32,
    pub bg_color: String,
    pub text_color: String,
    pub text: String,
}

/// The reason for each box `main` refuses, as it shows in the status slot.
const BAD_SIZE: &str = "Enter valid dimensions (e.g., 800 x 600)";
const TOO_BIG: &str = "Maximum dimension is 4096x4096";
const BAD_BACKGROUND: &str = "Pick a valid background color";
const BAD_TEXT_COLOR: &str = "Pick a valid text color";

/// A side as `main` reads it: `Number` of the text, rounded, with a blank box
/// and anything that is not a finite number refused.
fn side(text: &str) -> Option<f64> {
    if trim_js(text).is_empty() {
        return None;
    }
    let rounded = round(to_number(text));
    rounded.is_finite().then_some(rounded)
}

/// `main`'s `toPlaceholderOptions`: the first box that is wrong is the reason.
pub fn placeholder(fields: Fields<'_>) -> Result<Placeholder, String> {
    let (Some(width), Some(height)) = (side(fields.width), side(fields.height)) else {
        return Err(BAD_SIZE.to_owned());
    };
    if width <= 0.0 || height <= 0.0 {
        return Err(BAD_SIZE.to_owned());
    }
    let limit = f64::from(MAX_DIMENSION);
    if width > limit || height > limit {
        return Err(TOO_BIG.to_owned());
    }
    if !is_hex(fields.bg_color) {
        return Err(BAD_BACKGROUND.to_owned());
    }
    if !is_hex(fields.text_color) {
        return Err(BAD_TEXT_COLOR.to_owned());
    }
    Ok(Placeholder {
        width: pixels(width),
        height: pixels(height),
        bg_color: fields.bg_color.to_owned(),
        text_color: fields.text_color.to_owned(),
        text: fields.text.to_owned(),
    })
}

/// A whole number of pixels, from 1 to [`MAX_DIMENSION`].
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the side was rounded and held to 1 through 4096 above, so it is a whole number of a `u32`"
)]
fn pixels(side: f64) -> u32 {
    side as u32
}

/// `main`'s `HEX_PATTERN`, `^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$`.
pub fn is_hex(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        matches!(digits.len(), 3 | 6) && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

/// What the colour picker is given, `main`'s `toPickerHex`: the only form it
/// takes is `#rrggbb`. A short hex is written out, and what is not a hex is
/// black.
pub fn picker_hex(text: &str) -> String {
    if !is_hex(text) {
        return "#000000".to_owned();
    }
    match text.as_bytes() {
        [b'#', r, g, b] => {
            let (r, g, b) = (char::from(*r), char::from(*g), char::from(*b));
            format!("#{r}{r}{g}{g}{b}{b}")
        }
        _ => text.to_owned(),
    }
}

impl Placeholder {
    /// What the image says: the text, or its size as `800x600`.
    pub fn display_text(&self) -> String {
        if self.text.is_empty() {
            format!("{}x{}", self.width, self.height)
        } else {
            self.text.clone()
        }
    }

    /// What the files are called, before their extension.
    pub fn file_stem(&self) -> String {
        format!("placeholder-{}x{}", self.width, self.height)
    }

    /// What a screen reader is told about the preview.
    pub fn alt(&self) -> String {
        format!(
            "Placeholder preview: {}, background {}, text {}",
            self.display_text(),
            self.bg_color,
            self.text_color
        )
    }
}

#[cfg(test)]
mod tests;
