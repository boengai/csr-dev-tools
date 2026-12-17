//! Box Shadow Generator's CSS, `main`'s `src/utils/box-shadow.ts` and the
//! handlers of `BoxShadowGenerator.tsx`: a shadow as a `box-shadow` value, and
//! what a number typed into one of its five boxes does to it. `main` builds
//! the text with JavaScript's number-to-string, so every number goes through
//! `logic-aspect-ratio`'s `to_js_string`.

mod hex;

use logic_aspect_ratio::{round, to_js_string, to_number};

pub use hex::hex_to_rgba;

/// One of the five numbers of a shadow, each a slider on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    HOffset,
    VOffset,
    Blur,
    Spread,
    Alpha,
}

impl Field {
    /// The sliders, in the order `main` lays them out.
    pub const ALL: [Self; 5] = [
        Self::HOffset,
        Self::VOffset,
        Self::Blur,
        Self::Spread,
        Self::Alpha,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::HOffset => "Horizontal Offset",
            Self::VOffset => "Vertical Offset",
            Self::Blur => "Blur Radius",
            Self::Spread => "Spread Radius",
            Self::Alpha => "Opacity",
        }
    }

    /// The lowest and highest value of the slider.
    pub const fn range(self) -> (f64, f64) {
        match self {
            Self::HOffset | Self::VOffset | Self::Spread => (-100.0, 100.0),
            Self::Blur => (0.0, 200.0),
            Self::Alpha => (0.0, 100.0),
        }
    }
}

/// A shadow, `main`'s `BoxShadowConfig`. The numbers are numbers, as on `main`:
/// whatever `Number` read from a box, which need not be inside the slider's range.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxShadow {
    pub alpha: f64,
    pub blur: f64,
    pub color: String,
    pub h_offset: f64,
    pub inset: bool,
    pub spread: f64,
    pub v_offset: f64,
}

impl Default for BoxShadow {
    /// `main`'s `DEFAULT_BOX_SHADOW`.
    fn default() -> Self {
        Self {
            alpha: 25.0,
            blur: 8.0,
            color: "#000000".to_owned(),
            h_offset: 4.0,
            inset: false,
            spread: 0.0,
            v_offset: 4.0,
        }
    }
}

impl BoxShadow {
    /// What `field` holds, as `main` shows it in its box: `String(value)`.
    pub fn text(&self, field: Field) -> String {
        to_js_string(self.number(field))
    }

    fn number(&self, field: Field) -> f64 {
        match field {
            Field::HOffset => self.h_offset,
            Field::VOffset => self.v_offset,
            Field::Blur => self.blur,
            Field::Spread => self.spread,
            Field::Alpha => self.alpha,
        }
    }

    /// `main`'s `handleNumberChange`: `field` becomes `Number(text)`, and text
    /// that is not a number, a lone minus, changes nothing. An empty box is 0.
    pub fn set(&mut self, field: Field, text: &str) {
        let parsed = to_number(text);
        if parsed.is_nan() {
            return;
        }
        match field {
            Field::HOffset => self.h_offset = parsed,
            Field::VOffset => self.v_offset = parsed,
            Field::Blur => self.blur = parsed,
            Field::Spread => self.spread = parsed,
            Field::Alpha => self.alpha = parsed,
        }
    }

    /// `generateBoxShadowCSS`: the value, such as `4px 4px 8px 0px rgba(0, 0, 0, 0.25)`.
    pub fn css(&self) -> String {
        let prefix = if self.inset { "inset " } else { "" };
        let [h, v, blur, spread] =
            [self.h_offset, self.v_offset, self.blur, self.spread].map(to_js_string);
        let rgba = hex_to_rgba(&self.color, self.alpha);
        format!("{prefix}{h}px {v}px {blur}px {spread}px {rgba}")
    }

    /// The text of the output cell: the value as a declaration.
    pub fn declaration(&self) -> String {
        format!("box-shadow: {};", self.css())
    }
}

/// `Math.round(n * 100) / 100` on a percentage: the alpha channel of an `rgba()`.
fn alpha_channel(alpha: f64) -> f64 {
    round(alpha / 100.0 * 100.0) / 100.0
}

#[cfg(test)]
mod tests;
