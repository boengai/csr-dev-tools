//! What `main`'s `ColorPaletteGenerator.tsx` and its journeys do with the
//! options. The palettes are `logic-color-palette`'s, held to `main`'s there;
//! what is held here is what the Tool saves, draws and shows from them.

use dioxus::core::{AttributeValue, Mutation};
use dioxus::prelude::*;
use logic_color_palette::Harmony;
use ui::shells::generator::Edit;

use super::options::picker_hex;
use super::*;

fn palette_of(hex: &str, harmony: Harmony) -> Palette {
    Palette {
        harmony,
        hex: hex.to_owned(),
    }
}

/// `initial`, saved in the order `main` saves it.
#[test]
fn it_starts_on_analogous_around_blue() {
    let start = Palette::default();
    assert_eq!(start, palette_of("#3b82f6", Harmony::Analogous));
    assert_eq!(
        serde_json::to_string(&start).unwrap(),
        r##"{"harmony":"analogous","hex":"#3b82f6"}"##
    );
}

/// The persistence golden, as `main` wrote it.
#[test]
fn what_main_saved_is_read_back_and_written_the_same() {
    let saved = r##"{"harmony":"complementary","hex":"#10b981"}"##;
    let options: Palette = serde_json::from_str(saved).unwrap();
    assert_eq!(options, palette_of("#10b981", Harmony::Complementary));
    assert_eq!(serde_json::to_string(&options).unwrap(), saved);
}

/// A harmony that is none of the five does not decode, so the read takes the
/// default (ADR-0032 decision 4), as does a hex that is not text.
#[test]
fn a_harmony_that_is_none_of_the_five_is_not_an_option() {
    let saved = r##"{"harmony":"tetradic","hex":"#10b981"}"##;
    assert!(serde_json::from_str::<Palette>(saved).is_err());
    let saved = r#"{"harmony":"triadic","hex":7}"#;
    assert!(serde_json::from_str::<Palette>(saved).is_err());
}

/// The journey: five swatches on load, no Generate button, and the CSS the
/// palette's label copies.
#[test]
fn it_makes_five_swatches_on_load() {
    let made = swatches(&Palette::default()).unwrap();
    assert_eq!(made.swatches.len(), 5);
    let lines: Vec<_> = made.copy_all.split('\n').collect();
    assert_eq!(lines.len(), 5);
    assert!(lines[0].starts_with("--palette-1: #"), "{}", made.copy_all);
}

/// A swatch is filled with its hex, copies its hex and says its hex, RGB and
/// HSL, in whole numbers.
#[test]
fn a_swatch_has_its_hex_as_colour_and_value_and_three_details() {
    let made = swatches(&palette_of("#3b82f6", Harmony::Complementary)).unwrap();
    let first = &made.swatches[0];
    assert_eq!(
        (first.color.as_str(), first.value.as_str()),
        ("#3b82f6", "#3b82f6")
    );
    assert_eq!(
        first.details,
        ["#3b82f6", "rgb(59, 130, 246)", "hsl(217 91% 60%)"]
    );
    assert_eq!(made.swatches[2].details[0], "#f6af3b");
}

/// The journey: an invalid hex is in the status slot and the palette is cleared.
/// The layout fixture's `not-a-color` is the same error.
#[test]
fn an_invalid_hex_is_an_input_error() {
    for hex in ["#zzz", "not-a-color", "", "#ffff"] {
        let error = swatches(&palette_of(hex, Harmony::Analogous)).unwrap_err();
        assert_eq!(error, "Enter a valid hex color (e.g., #3B82F6)", "{hex:?}");
    }
}

/// `toPickerHex`.
#[test]
fn the_picker_is_given_six_digits_or_black() {
    for (hex, shown) in [
        ("#3b82f6", "#3b82f6"),
        ("#3B82F6", "#3B82F6"),
        ("#f0a", "#ff00aa"),
        ("#F0a", "#FF00aa"),
        ("3b82f6", "#000000"),
        ("f0a", "#000000"),
        ("#ffff", "#000000"),
        ("#fffff", "#000000"),
        ("#zzzzzz", "#000000"),
        ("#zzz", "#000000"),
        ("#", "#000000"),
        ("", "#000000"),
        ("#3b82f6 ", "#000000"),
        ("#ｆｆｆ", "#000000"),
    ] {
        assert_eq!(picker_hex(hex), shown, "{hex:?}");
    }
}

/// What the options drew: the text attributes set, and the text nodes made.
struct Drawn {
    attributes: Vec<(String, String)>,
    texts: Vec<String>,
}

impl Drawn {
    fn has(&self, name: &str, value: &str) -> bool {
        self.attributes.iter().any(|(n, v)| n == name && v == value)
    }
}

fn drawn(options: Palette) -> Drawn {
    let mut dom = VirtualDom::new_with_props(
        |options: Palette| {
            let set = use_callback(|_: Edit<Palette>| {});
            let typed = use_callback(|_: Edit<Palette>| {});
            draw(&options, set, typed)
        },
        options,
    );
    let mut drawn = Drawn {
        attributes: Vec::new(),
        texts: Vec::new(),
    };
    for edit in dom.rebuild_to_vec().edits {
        match edit {
            Mutation::SetAttribute {
                name,
                value: AttributeValue::Text(text),
                ..
            } => drawn.attributes.push((name.to_owned(), text)),
            Mutation::CreateTextNode { value, .. } => drawn.texts.push(value),
            _ => {}
        }
    }
    drawn
}

/// The three controls the journeys find by name, showing the options, and a
/// Copy for the hex.
#[test]
fn the_picker_the_hex_box_and_the_harmony_show_the_options() {
    let drawn = drawn(palette_of("#f0a", Harmony::Triadic));
    assert!(drawn.has("aria-label", "Color picker"));
    assert!(drawn.has("value", "#ff00aa"), "the picker takes six digits");
    assert!(drawn.has("value", "#f0a"), "the box shows what was typed");
    assert!(drawn.has("name", "hex-color"));
    assert!(drawn.has("aria-label", "Copy Hex to clipboard"));
    assert!(drawn.has("aria-label", "Harmony type"));
    assert!(drawn.texts.contains(&"Triadic".to_owned()));
}
