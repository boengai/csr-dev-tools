//! The five harmonies, each a list of hues and lightnesses around the base.

use logic_color::parse::Hsl;

use crate::{PaletteColor, color, normalize_hue};

/// `createLightnessVariant`: the colour with its lightness changed by `delta`,
/// held from 0 to 100.
fn lighter(hsl: Hsl, delta: f64) -> Hsl {
    Hsl {
        l: (hsl.l + delta).clamp(0.0, 100.0),
        ..hsl
    }
}

/// The colour turned `degrees` around the wheel.
fn turned(hsl: Hsl, degrees: f64) -> Hsl {
    Hsl {
        h: normalize_hue(hsl.h + degrees),
        ..hsl
    }
}

/// The colour of lightness `l`.
fn at(hsl: Hsl, l: f64) -> Hsl {
    Hsl { l, ..hsl }
}

fn made(colors: [Hsl; 5]) -> Result<Vec<PaletteColor>, String> {
    colors.into_iter().map(color).collect()
}

/// `generateComplementaryPalette`: the base, a darker base, the colour opposite
/// it, and that colour darker and lighter.
pub fn complementary(base: Hsl) -> Result<Vec<PaletteColor>, String> {
    let opposite = turned(base, 180.0);
    made([
        base,
        lighter(base, -15.0),
        opposite,
        lighter(opposite, -15.0),
        lighter(opposite, 15.0),
    ])
}

/// `generateAnalogousPalette`: the base and the colours 30 and 60 degrees to
/// each side of it.
pub fn analogous(base: Hsl) -> Result<Vec<PaletteColor>, String> {
    made([
        turned(base, -60.0),
        turned(base, -30.0),
        base,
        turned(base, 30.0),
        turned(base, 60.0),
    ])
}

/// `generateTriadicPalette`: the base, and each of the two colours 120 degrees
/// from it with a lighter one after.
pub fn triadic(base: Hsl) -> Result<Vec<PaletteColor>, String> {
    let (second, third) = (turned(base, 120.0), turned(base, 240.0));
    made([
        base,
        second,
        lighter(second, 15.0),
        third,
        lighter(third, 15.0),
    ])
}

/// `generateSplitComplementaryPalette`: the base, and each of the two colours
/// beside its opposite with a lighter one after.
pub fn split_complementary(base: Hsl) -> Result<Vec<PaletteColor>, String> {
    let (first, second) = (turned(base, 150.0), turned(base, 210.0));
    made([
        base,
        first,
        lighter(first, 15.0),
        second,
        lighter(second, 15.0),
    ])
}

/// `generateMonochromaticPalette`: the base's hue and saturation at five
/// lightnesses.
pub fn monochromatic(base: Hsl) -> Result<Vec<PaletteColor>, String> {
    made([15.0, 30.0, 50.0, 70.0, 85.0].map(|l| at(base, l)))
}
