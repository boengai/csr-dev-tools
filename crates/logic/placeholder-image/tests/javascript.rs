//! The differential test: the image against what `main`'s
//! `src/utils/placeholder-image.ts` and the Tool's `toPlaceholderOptions` and
//! `toPickerHex` answered in Node, over `javascript/corpus.json`.
//! `javascript/corpus.mjs` writes the corpus, running `main`'s own functions. It
//! covers every kind of side (blanks, signs, `0x` and `1e3`, fractions at a
//! half, `Infinity`, the limit and one past it, JavaScript's whitespace),
//! colours that are and are not hex, and text of every kind (markup, quotes,
//! characters past U+FFFF, long). Long SVGs and data URLs are held to a hash of
//! their UTF-16 units, and the fonts the canvas is set to, to their sequence.

use std::convert::Infallible;

use logic_placeholder_image::{
    Fields, canvas_font_size, css_font, is_hex, picker_hex, placeholder, svg_data_url,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Fonts {
    count: usize,
    hash: u32,
    last: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Generated {
    bg_color: String,
    height: String,
    text: String,
    text_color: String,
    width: String,
    error: Option<String>,
    alt: Option<String>,
    data_url_hash: Option<u32>,
    fonts: Option<Fonts>,
    stem: Option<String>,
    svg: Option<String>,
    svg_hash: Option<u32>,
}

#[derive(Deserialize)]
struct Colour {
    hex: String,
    picker: String,
    valid: bool,
}

#[derive(Deserialize)]
struct Corpus {
    generated: Vec<Generated>,
    picker: Vec<Colour>,
}

const CORPUS: &str = include_str!("javascript/corpus.json");

/// FNV-1a over UTF-16 units, as `corpus.mjs` writes it.
fn hash<'a>(units: impl IntoIterator<Item = &'a u16>) -> u32 {
    units.into_iter().fold(0x811c_9dc5_u32, |h, unit| {
        (h ^ u32::from(*unit)).wrapping_mul(0x0100_0193)
    })
}

fn hash_text(text: &str) -> u32 {
    hash(&text.encode_utf16().collect::<Vec<_>>())
}

#[test]
fn the_boxes_make_the_image_main_makes() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.generated.len() > 1000, "the corpus lost its inputs");
    let mut made = 0;
    for case in corpus.generated {
        let at = format!(
            "{:?} x {:?} {:?} {:?} {:?}",
            case.width, case.height, case.bg_color, case.text, case.text_color
        );
        let result = placeholder(Fields {
            width: &case.width,
            height: &case.height,
            bg_color: &case.bg_color,
            text: &case.text,
            text_color: &case.text_color,
        });
        if let Some(error) = case.error {
            assert_eq!(result.unwrap_err(), error, "{at}");
            continue;
        }
        made += 1;
        let image = result.unwrap_or_else(|error| panic!("{at}: {error}"));
        assert_eq!(Some(image.alt()), case.alt, "{at}");
        assert_eq!(Some(image.file_stem()), case.stem, "{at}");
        let svg = image.svg();
        if case.svg.is_some() {
            assert_eq!(Some(&svg), case.svg.as_ref(), "{at}");
        }
        assert_eq!(Some(hash_text(&svg)), case.svg_hash, "{at}");
        assert_eq!(
            Some(hash_text(&svg_data_url(&svg))),
            case.data_url_hash,
            "{at}"
        );
        check_fonts(&image, &case.fonts.unwrap(), &at);
    }
    assert!(made > 500, "the corpus lost its images");
}

/// The fonts the canvas is set to: one for each measure, then the one the text
/// is drawn in. The canvas of the corpus makes a text a `0.55` share of the
/// font wide for each UTF-16 unit.
fn check_fonts(image: &logic_placeholder_image::Placeholder, expected: &Fonts, at: &str) {
    let units = image.display_text().encode_utf16().count();
    let units = f64::from(u32::try_from(units).unwrap_or(u32::MAX));
    let mut fonts = Vec::new();
    let Ok(size) = canvas_font_size::<Infallible>(image.width, image.height, |size| {
        fonts.push(css_font(size));
        Ok(units * size * 0.55)
    });
    fonts.push(css_font(size));
    assert_eq!(fonts.len(), expected.count, "{at}");
    assert_eq!(fonts.last(), Some(&expected.last), "{at}");
    assert_eq!(hash_text(&fonts.join("\n")), expected.hash, "{at}");
}

#[test]
fn the_picker_and_the_hex_test_are_main_s() {
    let corpus: Corpus = serde_json::from_str(CORPUS).unwrap();
    assert!(corpus.picker.len() > 20);
    for case in corpus.picker {
        assert_eq!(is_hex(&case.hex), case.valid, "{:?}", case.hex);
        assert_eq!(picker_hex(&case.hex), case.picker, "{:?}", case.hex);
    }
}
