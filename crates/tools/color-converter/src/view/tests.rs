//! What `main`'s `ColorConvertor.tsx` draws that the state decides.

use dioxus::core::{AttributeValue, Mutation};

use super::*;

mod page;

use page::render;

fn blue() -> Converter {
    Converter::seeded(59, 130, 246)
}

fn typed(format: Format, text: &str) -> Converter {
    let mut state = Converter::default();
    state.type_into(format, text.to_owned());
    state
}

#[test]
fn the_page_has_the_six_boxes_with_their_labels_names_and_placeholders() {
    let page = render(Converter::default());
    for label in ["Hex", "RGB", "OKLCH", "HSL", "LAB", "LCH"] {
        assert_eq!(page.count(label), 1, "{label}");
    }
    assert_eq!(
        page.attrs("name"),
        ["hex", "rgb", "oklch", "hsl", "lab", "lch"]
    );
    assert_eq!(
        page.attrs("placeholder"),
        [
            "#000 or #000000",
            "rgb(0, 0, 0)",
            "oklch(0 0 0)",
            "hsl(0 0% 0%)",
            "lab(0 0 0)",
            "lch(0 0 0)"
        ]
    );
}

#[test]
fn each_box_shows_its_own_conversion() {
    let page = render(blue());
    let mut values = page.attrs("value");
    // The picker is the Tool's first child, and a render makes them last first.
    assert_eq!(values.pop(), Some("#3b82f6"));
    values.sort_unstable();
    assert_eq!(
        values,
        [
            "#3b82f6",
            "hsl(217.22 91.22% 59.80%)",
            "lab(55.63 17.54 -64.42)",
            "lch(55.63 66.77 285.23)",
            "oklch(0.6231 0.1880 259.81)",
            "rgb(59, 130, 246)",
        ]
    );
}

#[test]
fn the_picker_is_a_colour_input_named_color_picker_and_showing_the_hex_box() {
    let page = render(blue());
    assert_eq!(page.attrs("aria-label").last(), Some(&"Color picker"));
    assert_eq!(page.attrs("value").last(), Some(&"#3b82f6"));
}

#[test]
fn the_picker_shows_black_while_the_hex_box_is_not_a_full_hex() {
    assert_eq!(
        render(typed(Format::Hex, "#3b8")).attrs("value").last(),
        Some(&"#000000")
    );
}

#[test]
fn a_box_with_a_colour_has_a_swatch_of_it_and_an_empty_one_a_thinking_face() {
    let page = render(blue());
    assert_eq!(
        page.attrs("background-color"),
        [
            "#3b82f6",
            "rgb(59, 130, 246)",
            "oklch(0.6231 0.1880 259.81)",
            "hsl(217.22 91.22% 59.80%)",
            "lab(55.63 17.54 -64.42)",
            "lch(55.63 66.77 285.23)",
        ]
    );
    assert_eq!(page.attrs("alt").len(), 0);
    let empty = render(Converter::default());
    assert_eq!(empty.attrs("background-color").len(), 0);
    assert_eq!(empty.attrs("alt"), ["thinking-face"; 6]);
    let one = render(typed(Format::Rgb, "rgb(1, 2, 3)"));
    assert_eq!(one.attrs("background-color"), ["rgb(1, 2, 3)"]);
    assert_eq!(one.attrs("alt"), ["thinking-face"; 5]);
}

/// ADR-0034 §11: a swatch's colour is a style property, which the browser
/// parses as a colour, and never a `style` string, which it would read as CSS.
#[test]
fn text_that_breaks_out_of_a_colour_is_a_style_property_and_never_a_style_string() {
    let evil = "red; background-image: url(https://example.com/x)\" onload=\"alert(1)";
    let mut state = Converter::default();
    state.settle(Format::Hex, evil);
    let edits = VirtualDom::new_with_props(page::app, state)
        .rebuild_to_vec()
        .edits;
    let mut properties = Vec::new();
    for edit in edits {
        if let Mutation::SetAttribute {
            name,
            value: AttributeValue::Text(value),
            ns,
            ..
        } = edit
        {
            assert_ne!(name, "style", "a style string");
            assert!(!name.starts_with("on"), "{name}");
            if ns == Some("style") {
                properties.push((name, value));
            }
        }
    }
    assert_eq!(properties, [("background-color", evil.to_owned())]);
}

#[test]
fn typed_markup_is_text() {
    let page = render(typed(Format::Hex, "<img src=x onerror=alert(1)>"));
    assert!(
        page.attrs("value")
            .contains(&"<img src=x onerror=alert(1)>")
    );
    assert!(page.attrs("src").iter().all(|src| !src.contains("onerror")));
}

#[test]
fn the_status_says_the_error_and_the_other_boxes_are_empty() {
    let mut state = blue();
    state.settle(Format::Hex, "#ZZZZZZ");
    let page = render(state);
    assert_eq!(page.count("Enter a valid hex color (e.g., #3B82F6)"), 1);
    let mut values = page.attrs("value");
    values.sort_unstable();
    assert_eq!(values, ["", "", "", "", "", "#000000", "#ZZZZZZ"]);
    assert_eq!(
        render(blue()).count("Enter a valid hex color (e.g., #3B82F6)"),
        0
    );
}

#[test]
fn each_box_has_a_copy_button_named_for_it() {
    let page = render(blue());
    assert_eq!(
        page.attrs("aria-label")
            .into_iter()
            .filter(|label| label.starts_with("Copy"))
            .collect::<Vec<_>>(),
        [
            "Copy Hex to clipboard",
            "Copy RGB to clipboard",
            "Copy OKLCH to clipboard",
            "Copy HSL to clipboard",
            "Copy LAB to clipboard",
            "Copy LCH to clipboard"
        ]
    );
}
