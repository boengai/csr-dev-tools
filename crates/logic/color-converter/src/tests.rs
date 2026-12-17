//! What `main`'s `ColorConvertor.tsx` does with the boxes. The conversion's own
//! cases (`src/wasm/color.spec.ts`) are `logic-color`'s tests.

use super::*;

mod formats;

const BLUE: &str = "#3b82f6";

fn blue() -> Converter {
    let mut converter = Converter::default();
    converter.settle(Format::Hex, BLUE);
    converter
}

fn texts(converter: &Converter) -> Vec<&str> {
    Format::ALL
        .iter()
        .map(|&format| converter.fields().get(format))
        .collect()
}

#[test]
fn it_opens_empty_and_with_no_error() {
    let converter = Converter::default();
    assert_eq!(texts(&converter), ["", "", "", "", "", ""]);
    assert_eq!(converter.error(), None);
}

#[test]
fn the_seed_is_an_rgb_colour_converted_to_every_box() {
    let converter = Converter::seeded(59, 130, 246);
    assert_eq!(
        texts(&converter),
        [
            "#3b82f6",
            "rgb(59, 130, 246)",
            "oklch(0.6231 0.1880 259.81)",
            "hsl(217.22 91.22% 59.80%)",
            "lab(55.63 17.54 -64.42)",
            "lch(55.63 66.77 285.23)",
        ]
    );
    assert_eq!(converter.error(), None);
}

#[test]
fn a_colour_fills_every_box_and_the_source_keeps_its_text_as_typed() {
    let mut converter = Converter::default();
    converter.settle(Format::Hex, "#3B82F6");
    assert_eq!(converter.fields().get(Format::Hex), "#3B82F6");
    assert_eq!(converter.fields().get(Format::Rgb), "rgb(59, 130, 246)");
    let mut converter = Converter::default();
    converter.settle(Format::Hsl, "hsl(217 91% 60%)");
    assert_eq!(converter.fields().get(Format::Hsl), "hsl(217 91% 60%)");
    assert_eq!(converter.fields().get(Format::Hex), "#3c83f6");
}

#[test]
fn text_that_is_no_colour_leaves_only_its_own_box_and_says_which_format_it_wants() {
    let mut converter = blue();
    converter.settle(Format::Hex, "#ZZZZZZ");
    assert_eq!(texts(&converter), ["#ZZZZZZ", "", "", "", "", ""]);
    assert_eq!(
        converter.error(),
        Some("Enter a valid hex color (e.g., #3B82F6)")
    );
    converter.settle(Format::Rgb, "rgb(256, 0, 0)");
    assert_eq!(texts(&converter), ["", "rgb(256, 0, 0)", "", "", "", ""]);
    assert_eq!(
        converter.error(),
        Some("Enter a valid RGB color (e.g., rgb(59, 130, 246))")
    );
}

#[test]
fn a_colour_after_an_error_clears_it() {
    let mut converter = blue();
    converter.settle(Format::Hex, "nope");
    converter.settle(Format::Hex, "#fff");
    assert_eq!(converter.error(), None);
    assert_eq!(converter.fields().get(Format::Rgb), "rgb(255, 255, 255)");
}

#[test]
fn typing_sets_the_box_and_leaves_the_others_until_it_is_converted() {
    let mut converter = blue();
    assert_eq!(
        converter.type_into(Format::Rgb, "rgb(1, 2, 3)".to_owned()),
        Typed::Pending
    );
    assert_eq!(converter.fields().get(Format::Rgb), "rgb(1, 2, 3)");
    assert_eq!(converter.fields().get(Format::Hex), BLUE);
}

#[test]
fn typing_keeps_an_error_until_the_text_is_converted() {
    let mut converter = blue();
    converter.settle(Format::Hex, "nope");
    assert_eq!(
        converter.type_into(Format::Hex, "#12".to_owned()),
        Typed::Pending
    );
    assert!(converter.error().is_some());
}

#[test]
fn a_blank_box_clears_the_error_and_touches_no_other_box() {
    let mut converter = blue();
    assert_eq!(
        converter.type_into(Format::Hex, String::new()),
        Typed::Blank
    );
    assert_eq!(converter.fields().get(Format::Hex), "");
    assert_eq!(converter.fields().get(Format::Rgb), "rgb(59, 130, 246)");
    converter.settle(Format::Hex, "nope");
    assert!(converter.error().is_some());
    assert_eq!(
        converter.type_into(Format::Hex, " \t\u{a0}\u{feff}\n".to_owned()),
        Typed::Blank
    );
    assert_eq!(converter.error(), None);
}

#[test]
fn blank_is_what_javascripts_trim_removes() {
    let mut converter = Converter::default();
    // U+0085 is not whitespace to `trim`, and U+FEFF is.
    assert_eq!(
        converter.type_into(Format::Hex, "\u{85}".to_owned()),
        Typed::Pending
    );
    assert_eq!(
        converter.type_into(Format::Hex, "\u{feff}".to_owned()),
        Typed::Blank
    );
}

#[test]
fn the_picker_shows_the_hex_box_when_it_is_six_digits_in_either_case() {
    for hex in [
        "#3b82f6", "#3B82F6", "#000000", "#abcdef", "#ABCDEF", "#0aF9fF",
    ] {
        let mut converter = Converter::default();
        assert_eq!(
            converter.type_into(Format::Hex, hex.to_owned()),
            Typed::Pending
        );
        assert_eq!(converter.picker_value(), hex);
    }
}

#[test]
fn the_picker_shows_black_for_any_other_hex_box() {
    for hex in [
        "",
        "#",
        "#fff",
        "#12345",
        "#1234567",
        "3b82f6",
        "#3b82fg",
        "#3b82f6 ",
        " #3b82f6",
        "#３b82f6",
        "##3b82f",
        "#3b82f\n",
        "#ff00ff00",
    ] {
        let mut converter = Converter::default();
        converter.type_into(Format::Hex, hex.to_owned());
        assert_eq!(converter.picker_value(), "#000000", "{hex:?}");
    }
}

#[test]
fn a_picked_colour_is_converted_at_once() {
    let mut converter = Converter::seeded(1, 2, 3);
    converter.settle(Format::Hex, "#ff0000");
    assert_eq!(converter.fields().get(Format::Hex), "#ff0000");
    assert_eq!(converter.fields().get(Format::Rgb), "rgb(255, 0, 0)");
    assert_eq!(converter.picker_value(), "#ff0000");
}
