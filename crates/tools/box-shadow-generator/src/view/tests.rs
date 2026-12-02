//! What `main`'s `BoxShadowGenerator.tsx` draws that the state decides.

mod page;

use page::render;

use super::*;

fn inset() -> BoxShadow {
    BoxShadow {
        inset: true,
        ..BoxShadow::default()
    }
}

#[test]
fn the_page_has_the_five_sliders_with_their_labels_in_order() {
    let page = render(BoxShadow::default(), "#ffffff");
    let labels = Field::ALL.map(Field::label);
    assert_eq!(
        labels,
        [
            "Horizontal Offset",
            "Vertical Offset",
            "Blur Radius",
            "Spread Radius",
            "Opacity"
        ]
    );
    for label in labels {
        assert_eq!(page.count(label), 1, "{label}");
    }
}

#[test]
fn each_slider_holds_its_number_between_its_bounds() {
    let page = render(BoxShadow::default(), "#ffffff");
    assert_eq!(
        page.attrs("min"),
        [
            "-100", "-100", "-100", "-100", "0", "0", "-100", "-100", "0", "0"
        ]
    );
    assert_eq!(
        page.attrs("max"),
        [
            "100", "100", "100", "100", "200", "200", "100", "100", "100", "100"
        ]
    );
}

#[test]
fn the_sliders_show_the_default_shadow_and_the_pickers_their_colours() {
    let page = render(BoxShadow::default(), "#ffffff");
    // Each slider is a range and a number box, and a render makes them in no
    // order a reader can lean on.
    let mut values = page.attrs("value");
    values.sort_unstable();
    assert_eq!(
        values,
        [
            "#000000", "#ffffff", "0", "0", "25", "25", "4", "4", "4", "4", "8", "8"
        ]
    );
}

#[test]
fn the_pickers_are_named_for_the_colour_and_the_background() {
    let page = render(BoxShadow::default(), "#ffffff");
    let labels = page.attrs("aria-label");
    assert!(labels.contains(&"Color") && labels.contains(&"BG"));
}

#[test]
fn the_inset_button_says_whether_it_is_pressed() {
    assert_eq!(
        render(BoxShadow::default(), "#fff").attrs("aria-pressed"),
        ["false"]
    );
    assert_eq!(render(inset(), "#fff").attrs("aria-pressed"), ["true"]);
    assert!(
        render(inset(), "#fff")
            .attrs("aria-label")
            .contains(&"Toggle inset shadow")
    );
}

#[test]
fn the_output_is_the_declaration_with_a_copy_button_for_it() {
    let page = render(BoxShadow::default(), "#ffffff");
    assert_eq!(
        page.count("box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);"),
        1
    );
    assert!(
        page.attrs("aria-label")
            .contains(&"Copy CSS box-shadow to clipboard")
    );
    let page = render(inset(), "#ffffff");
    assert_eq!(
        page.count("box-shadow: inset 4px 4px 8px 0px rgba(0, 0, 0, 0.25);"),
        1
    );
}

#[test]
fn the_preview_wears_the_shadow_and_the_background_as_style_properties() {
    let page = render(BoxShadow::default(), "#336699");
    assert_eq!(
        page.style().0,
        [
            ("background-color", "#336699"),
            ("box-shadow", "4px 4px 8px 0px rgba(0, 0, 0, 0.25)")
        ]
    );
    // The sliders' fills are widths in percent, set by `Slider` the same way.
    assert_eq!(page.widths(), ["52%", "52%", "4%", "50%", "25%"]);
}

/// ADR-0034 §11: the preview's CSS is a style property, which the browser
/// parses as a value, and never a `style` string, which it would read as CSS.
/// Not even a colour or a background that is text of the visitor's own gets
/// out of its property.
#[test]
fn text_that_breaks_out_of_a_value_is_a_style_property_and_never_a_style_string() {
    let evil = "red; background-image: url(https://example.com/x)\" onload=\"alert(1)";
    let shadow = BoxShadow {
        color: evil.to_owned(),
        ..BoxShadow::default()
    };
    let page = render(shadow.clone(), evil);
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    assert_eq!(
        properties,
        [
            ("background-color", evil),
            ("box-shadow", shadow.css().as_str())
        ]
    );
}

#[test]
fn typed_markup_is_text() {
    let markup = "<img src=x onerror=alert(1)>";
    let page = render(
        BoxShadow {
            color: markup.to_owned(),
            ..BoxShadow::default()
        },
        markup,
    );
    assert!(page.attrs("src").iter().all(|src| !src.contains("onerror")));
    assert_eq!(
        page.count("box-shadow: 4px 4px 8px 0px rgba(NaN, NaN, NaN, 0.25);"),
        1
    );
}
