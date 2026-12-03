//! The differential test: the palettes against what `main`'s
//! `src/utils/color-palette.ts` and the Tool's `generate` answered in Node, over
//! `javascript/corpus.json`. `javascript/corpus.mjs` writes the corpus, with
//! `main`'s own functions over a Node build of the same wasm module `color`. It
//! covers short and long hex, case, whitespace of every kind, text that is no
//! colour, and a base colour in HSL at the edges of every range, among them the
//! hues that two decimals round up to 360.

use logic_color_palette::{Harmony, Hsl, PaletteColor, format_palette_as_css, palette};
use serde::Deserialize;

#[derive(Deserialize)]
struct Swatch {
    details: [String; 3],
    h: String,
    s: String,
    l: String,
}

/// The Tool's `generate` for a text and a harmony.
#[derive(Deserialize)]
struct Generated {
    hex: String,
    harmony: Harmony,
    error: Option<String>,
    css: Option<String>,
    swatches: Option<Vec<Swatch>>,
}

/// One colour of a palette made from HSL: hex, RGB, then its HSL as text.
type Colour = (String, String, String, String, String);

/// A harmony straight from an HSL colour, or none when `main` threw.
#[derive(Deserialize)]
struct Direct {
    harmony: Harmony,
    h: String,
    s: String,
    l: String,
    colors: Option<Vec<Colour>>,
}

#[derive(Deserialize)]
struct Corpus {
    colors: Vec<Direct>,
    generated: Vec<Generated>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

#[test]
fn a_typed_text_makes_the_palette_main_makes() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.generated.len() > 1000, "the corpus lost its inputs");
    for case in corpus.generated {
        let made = palette(&case.hex, case.harmony);
        let at = format!("{:?} {:?}", case.hex, case.harmony);
        let (Some(swatches), Some(css)) = (case.swatches, case.css) else {
            assert_eq!(made.unwrap_err(), case.error.unwrap(), "{at}");
            continue;
        };
        let made = made.unwrap_or_else(|error| panic!("{at}: {error}"));
        assert_eq!(made.len(), swatches.len(), "{at}");
        assert_eq!(format_palette_as_css(&made), css, "{at}");
        for (color, swatch) in made.iter().zip(&swatches) {
            let details = [color.hex.clone(), color.rgb.clone(), color.hsl_label()];
            assert_eq!(details, swatch.details, "{at}");
            let hsl = [color.hsl.h, color.hsl.s, color.hsl.l];
            let main = [&swatch.h, &swatch.s, &swatch.l].map(|text| number(text));
            assert_eq!(hsl.map(f64::to_bits), main.map(f64::to_bits), "{at}");
        }
    }
}

/// A number as the corpus writes it, read exactly. A text that is no number is
/// NaN, which no colour of the palette equals.
fn number(text: &str) -> f64 {
    text.parse().unwrap_or(f64::NAN)
}

/// A colour of the palette, or of the corpus, with its three numbers as bits.
type Bits = (String, String, [u64; 3]);

fn bits(color: &PaletteColor) -> Bits {
    let Hsl { h, s, l } = color.hsl;
    (
        color.hex.clone(),
        color.rgb.clone(),
        [h, s, l].map(f64::to_bits),
    )
}

fn main_bits((hex, rgb, h, s, l): &Colour) -> Bits {
    (
        hex.clone(),
        rgb.clone(),
        [h, s, l].map(|text| number(text).to_bits()),
    )
}

#[test]
fn a_colour_in_hsl_makes_the_palette_main_makes_or_fails_as_it_throws() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.colors.len() > 500, "the corpus lost its inputs");
    let mut threw = 0;
    for case in corpus.colors {
        let base = Hsl {
            h: number(&case.h),
            s: number(&case.s),
            l: number(&case.l),
        };
        let at = format!("{:?} {} {} {}", case.harmony, case.h, case.s, case.l);
        let palette = case.harmony.colors(base);
        if let Some(colors) = case.colors {
            let made: Vec<_> = palette.expect(&at).iter().map(bits).collect();
            let main: Vec<_> = colors.iter().map(main_bits).collect();
            assert_eq!(made, main, "{at}");
        } else {
            assert!(palette.is_err(), "{at}: main threw");
            threw += 1;
        }
    }
    assert!(threw > 20, "the corpus lost the colours that throw");
}
