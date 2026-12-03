//! What `main`'s `BorderRadiusGenerator.tsx` draws that the state decides.

mod page;

use page::render;

use super::*;

fn asymmetric() -> BorderRadius {
    BorderRadius::new(true, [8.0; 4], [8.0; 4])
}

#[test]
fn the_page_has_a_slider_for_each_corner_labelled_for_it() {
    let page = render(BorderRadius::default(), "#6366f1");
    for label in ["Top Left", "Top Right", "Bottom Right", "Bottom Left"] {
        assert_eq!(page.count(label), 1, "{label}");
    }
    assert_eq!(page.count("Top Left V"), 0);
    assert_eq!(
        page.attrs("max").len(),
        8,
        "four sliders, a range and a box each"
    );
}

#[test]
fn asymmetric_corners_have_a_horizontal_and_a_vertical_slider() {
    let page = render(asymmetric(), "#6366f1");
    for corner in ["Top Left", "Top Right", "Bottom Right", "Bottom Left"] {
        assert_eq!(page.count(&format!("{corner} H")), 1, "{corner} H");
        assert_eq!(page.count(&format!("{corner} V")), 1, "{corner} V");
        assert_eq!(page.count(corner), 0, "{corner}");
    }
    assert_eq!(page.attrs("max").len(), 16);
}

#[test]
fn each_slider_holds_its_number_between_zero_and_a_hundred() {
    for page in [
        render(BorderRadius::default(), "#fff"),
        render(asymmetric(), "#fff"),
    ] {
        assert!(page.attrs("min").iter().all(|min| *min == "0"));
        assert!(page.attrs("max").iter().all(|max| *max == "100"));
    }
}

#[test]
fn the_sliders_show_their_radii_and_the_picker_its_colour() {
    let mut radius = asymmetric();
    radius.set(Corner::TopLeft, Axis::Horizontal, "10");
    radius.set(Corner::BottomLeft, Axis::Vertical, "75");
    let page = render(radius, "#336699");
    // Each slider is a range and a number box, and a render makes them in no
    // order a reader can lean on.
    let mut values = page.attrs("value");
    values.sort_unstable();
    let mut want = vec!["#336699", "10", "10", "75", "75"];
    want.extend(["8"; 12]);
    want.sort_unstable();
    assert_eq!(values, want);
}

#[test]
fn the_asymmetric_button_says_whether_it_is_pressed() {
    let page = render(BorderRadius::default(), "#fff");
    assert_eq!(page.attrs("aria-pressed"), ["false"]);
    assert_eq!(
        page.count("Asymmetric"),
        0,
        "its text is fixed in the template"
    );
    assert_eq!(render(asymmetric(), "#fff").attrs("aria-pressed"), ["true"]);
}

#[test]
fn the_picker_is_named_for_the_background() {
    let page = render(BorderRadius::default(), "#6366f1");
    assert!(page.attrs("aria-label").contains(&"BG"));
}

#[test]
fn the_output_is_the_declaration_with_a_copy_button_for_it() {
    let page = render(BorderRadius::default(), "#6366f1");
    assert_eq!(page.count("border-radius: 8px;"), 1);
    assert_eq!(page.count("CSS"), 1);
    assert!(page.attrs("aria-label").contains(&"Copy CSS to clipboard"));
    let mut radius = asymmetric();
    radius.set(Corner::TopLeft, Axis::Vertical, "5");
    assert_eq!(
        render(radius, "#6366f1").count("border-radius: 8px / 5px 8px 8px;"),
        1
    );
}

#[test]
fn the_preview_wears_the_radius_and_the_background_as_style_properties() {
    let page = render(BorderRadius::default(), "#336699");
    assert_eq!(
        page.style().0,
        [("background-color", "#336699"), ("border-radius", "8px")]
    );
    // The sliders' fills are widths in percent, set by `Slider` the same way.
    assert_eq!(page.widths(), ["8%", "8%", "8%", "8%"]);
}

/// ADR-0034 §11: the preview's radius is a style property, which the browser
/// parses as a value, and never a `style` string, which it would read as CSS.
/// Not even a background that is text of the visitor's own gets out of its
/// property, and a radius is only ever numbers.
#[test]
fn text_that_breaks_out_of_a_value_is_a_style_property_and_never_a_style_string() {
    let evil = "red; background-image: url(https://example.com/x)\" onload=\"alert(1)";
    let mut radius = asymmetric();
    radius.set(Corner::TopLeft, Axis::Horizontal, evil);
    radius.set(Corner::TopRight, Axis::Vertical, "1px; color: red");
    let page = render(radius.clone(), evil);
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    assert_eq!(
        properties,
        [
            ("background-color", evil),
            ("border-radius", radius.css().as_str())
        ]
    );
    assert_eq!(radius.css(), "NaNpx 8px 8px / 8px NaNpx 8px 8px");
}

#[test]
fn typed_markup_is_text() {
    let markup = "<img src=x onerror=alert(1)>";
    let page = render(BorderRadius::default(), markup);
    assert!(page.attrs("src").iter().all(|src| !src.contains("onerror")));
    assert_eq!(page.count("border-radius: 8px;"), 1);
}
