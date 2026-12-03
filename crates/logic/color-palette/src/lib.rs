//! Color Palette Generator's palettes, `main`'s `src/utils/color-palette.ts`
//! and the `generate` of `ColorPaletteGenerator.tsx`: five colours from a base
//! colour and a harmony, and the CSS custom properties that name them. Colours
//! go through `logic-color`, the crate `main`'s wasm module `color` is built
//! from, by the same steps `main` takes: the base colour to HSL as text with two
//! decimals, each variant to text with two decimals and back to a colour.

mod harmony;

use logic_aspect_ratio::{round, trim_js};
use logic_color::convert_color;
pub use logic_color::parse::Hsl;
use logic_color::parse::parse_hsl;
use serde::{Deserialize, Serialize};

pub use harmony::{analogous, complementary, monochromatic, split_complementary, triadic};

/// What the status slot says when the base colour is not a hex colour.
pub const INVALID_HEX: &str = "Enter a valid hex color (e.g., #3B82F6)";

/// How the other colours of a palette are found from the base colour. It is
/// saved by its key, as `main` saves it.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Harmony {
    #[default]
    Analogous,
    Complementary,
    Triadic,
    SplitComplementary,
    Monochromatic,
}

impl Harmony {
    /// The harmonies, in the order `main`'s select lists them, each with the
    /// key it is saved by and the label the select shows.
    pub const ALL: [(Self, &'static str, &'static str); 5] = [
        (Self::Analogous, "analogous", "Analogous"),
        (Self::Complementary, "complementary", "Complementary"),
        (Self::Triadic, "triadic", "Triadic"),
        (
            Self::SplitComplementary,
            "split-complementary",
            "Split-Complementary",
        ),
        (Self::Monochromatic, "monochromatic", "Monochromatic"),
    ];

    /// The harmony a key names.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, of, _)| *of == key)
            .map(|(harmony, ..)| *harmony)
    }

    /// The key a harmony is saved by.
    pub fn key(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(of, ..)| *of == self)
            .map_or("", |(_, key, _)| key)
    }

    /// The five colours of this harmony around `base`.
    pub fn colors(self, base: Hsl) -> Result<Vec<PaletteColor>, String> {
        match self {
            Self::Analogous => analogous(base),
            Self::Complementary => complementary(base),
            Self::Triadic => triadic(base),
            Self::SplitComplementary => split_complementary(base),
            Self::Monochromatic => monochromatic(base),
        }
    }
}

/// One colour of a palette, `main`'s `PaletteColor`: written as hex and as
/// RGB, and the HSL it was made from.
#[derive(Clone, Debug)]
pub struct PaletteColor {
    pub hex: String,
    pub rgb: String,
    pub hsl: Hsl,
}

impl PaletteColor {
    /// The HSL, as a swatch says it: whole numbers.
    pub fn hsl_label(&self) -> String {
        let Hsl { h, s, l } = self.hsl;
        format!("hsl({} {}% {}%)", whole(h), whole(s), whole(l))
    }
}

/// `Math.round`, written as an integer. A colour is never beyond the range of
/// one, so the cast cannot lose anything.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an hsl component is from 0 to 360"
)]
fn whole(value: f64) -> i64 {
    round(value) as i64
}

/// `normalizeHue`: a hue turned into the range from 0 up to 360.
pub fn normalize_hue(hue: f64) -> f64 {
    ((hue % 360.0) + 360.0) % 360.0
}

/// `hexToHsl`: a hex colour as the HSL `logic-color` writes for it, which is
/// to two decimals.
pub fn hex_to_hsl(hex: &str) -> Result<Hsl, String> {
    parse_hsl(&convert_color(hex, "hex")?.hsl)
}

/// `value.toFixed(2)`. JavaScript rounds a number that is exactly halfway
/// (`8.625`, which is an eighth) away from zero, where Rust's `{:.2}` rounds it
/// to the even digit; anywhere else they write the same. A multiple of an
/// eighth is moved one step away from zero first: a halfway number then rounds
/// as JavaScript's does, and any other is written as it was.
fn fixed(value: f64) -> String {
    let eighth = (value * 8.0).fract().abs() <= 0.0;
    let value = match (eighth, value.is_sign_negative()) {
        (false, _) => value,
        (true, false) => value.next_up(),
        (true, true) => value.next_down(),
    };
    format!("{value:.2}")
}

/// `createPaletteColor`: the colour `hsl` is, written with two decimals and
/// converted back. A hue that two decimals round up to 360 is not a colour.
fn color(hsl: Hsl) -> Result<PaletteColor, String> {
    let text = format!("hsl({} {}% {}%)", fixed(hsl.h), fixed(hsl.s), fixed(hsl.l));
    let converted = convert_color(&text, "hsl")?;
    Ok(PaletteColor {
        hex: converted.hex,
        rgb: converted.rgb,
        hsl,
    })
}

/// `generatePalette`: the palette of `harmony` for a base colour written as
/// hex.
pub fn generate_palette(base_color: &str, harmony: Harmony) -> Result<Vec<PaletteColor>, String> {
    harmony.colors(hex_to_hsl(base_color)?)
}

/// The palette the Tool shows for what is typed: the text, without the
/// whitespace JavaScript trims, must be a hex colour of three or six digits
/// with at most one `#` (`main`'s `/^#?([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/`; the
/// base colour is read by `parse_hex`, which takes any number of them), and a
/// base colour that then fails is the same error. The reason is for the status
/// slot.
pub fn palette(hex: &str, harmony: Harmony) -> Result<Vec<PaletteColor>, String> {
    let hex = trim_js(hex);
    let more_than_one_hash = hex
        .strip_prefix('#')
        .is_some_and(|digits| digits.starts_with('#'));
    if more_than_one_hash {
        return Err(INVALID_HEX.to_owned());
    }
    generate_palette(hex, harmony).map_err(|_| INVALID_HEX.to_owned())
}

/// `formatPaletteAsCss`: a custom property for each colour, numbered from 1.
pub fn format_palette_as_css(palette: &[PaletteColor]) -> String {
    palette
        .iter()
        .enumerate()
        .map(|(index, color)| format!("--palette-{}: {};", index + 1, color.hex))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests;
