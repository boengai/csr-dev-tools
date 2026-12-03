//! What `main`'s `GradientGenerator.tsx` draws that the state decides.

mod page;

use page::render;

use super::*;

fn with_stops(count: usize) -> Gradient {
    let mut gradient = Gradient::default();
    for _ in 2..count {
        gradient.add_stop();
    }
    gradient
}

fn radial() -> Gradient {
    Gradient::of_kind(GradientType::Radial)
}

#[test]
fn the_type_select_is_named_and_shows_the_type() {
    let page = render(Gradient::default());
    assert!(page.attrs("aria-label").contains(&"Gradient type"));
    assert_eq!(page.count("Linear"), 1);
    assert_eq!(render(radial()).count("Radial"), 1);
}

#[test]
fn a_linear_gradient_has_an_angle_slider_between_zero_and_360() {
    let page = render(Gradient::default());
    assert_eq!(page.count("Angle"), 1);
    assert!(page.attrs("max").contains(&"360"));
    assert!(page.attrs("value").contains(&"135"));
}

#[test]
fn a_radial_gradient_has_no_angle_slider() {
    let page = render(radial());
    assert_eq!(page.count("Angle"), 0);
    assert!(!page.attrs("max").contains(&"360"));
}

#[test]
fn each_stop_has_a_colour_and_a_position_slider_named_for_its_number() {
    let page = render(with_stops(3));
    for number in 1..=3 {
        assert_eq!(page.count(&format!("Position {number}")), 1, "{number}");
        let name = format!("Gradient stop {number} color");
        assert!(page.attrs("aria-label").contains(&name.as_str()), "{name}");
    }
    assert_eq!(page.count("Position 4"), 0);
    assert_eq!(page.count("Color Stops"), 1);
    assert_eq!(page.count("+ Add Stop"), 1);
}

#[test]
fn the_position_sliders_run_from_zero_to_a_hundred() {
    let page = render(radial());
    assert_eq!(
        page.attrs("min"),
        ["0"; 4],
        "two sliders, a range and a box each"
    );
    assert_eq!(page.attrs("max"), ["100"; 4]);
}

#[test]
fn the_pickers_and_sliders_show_the_stops() {
    let mut gradient = with_stops(3);
    gradient.set_position(2, "40");
    let page = render(gradient);
    let mut values = page.attrs("value");
    values.sort_unstable();
    let mut want = vec![
        "#667eea", "#764ba2", "#f093fb", "0", "0", "100", "100", "135", "135", "40", "40",
    ];
    want.sort_unstable();
    assert_eq!(values, want);
}

#[test]
fn a_stop_cannot_be_removed_while_there_are_only_two() {
    let page = render(Gradient::default());
    assert_eq!(page.count("✕"), 0);
    assert!(
        page.attrs("aria-label")
            .iter()
            .all(|name| !name.starts_with("Remove"))
    );
}

#[test]
fn with_more_than_two_each_stop_has_a_remove_button_named_for_its_number() {
    let page = render(with_stops(4));
    assert_eq!(page.count("✕"), 4);
    for number in 1..=4 {
        let name = format!("Remove stop {number}");
        assert!(page.attrs("aria-label").contains(&name.as_str()), "{name}");
    }
}

#[test]
fn the_output_is_the_declaration_with_a_copy_button_for_it() {
    let page = render(Gradient::default());
    let css = "background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);";
    assert_eq!(page.count(css), 1);
    assert_eq!(page.count("CSS Output"), 1);
    assert!(
        page.attrs("aria-label")
            .contains(&"Copy CSS gradient to clipboard")
    );
    assert_eq!(
        render(radial()).count("background: radial-gradient(circle, #667eea 0%, #764ba2 100%);"),
        1
    );
}

#[test]
fn the_preview_wears_the_gradient_as_a_style_property() {
    let page = render(Gradient::default());
    assert_eq!(
        page.style().0,
        [(
            "background-image",
            "linear-gradient(135deg, #667eea 0%, #764ba2 100%)"
        )]
    );
    // The sliders' fills are widths in percent, set by `Slider` the same way.
    let mut widths = page.widths();
    widths.sort_unstable();
    assert_eq!(widths, ["0%", "100%", "37.5%"]);
}

/// ADR-0034 §11: the preview's gradient is a style property, which the browser
/// parses as a value, and never a `style` string, which it would read as CSS.
/// Not even a colour that is text of the visitor's own gets out of its
/// property.
#[test]
fn text_that_breaks_out_of_a_value_is_a_style_property_and_never_a_style_string() {
    let evil = "red; background-image: url(https://example.com/x)\" onload=\"alert(1)";
    let mut gradient = Gradient::default();
    gradient.set_color(0, evil);
    let page = render(gradient.clone());
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    assert_eq!(properties, [("background-image", gradient.css().as_str())]);
    assert!(gradient.css().contains(evil));
    assert_eq!(page.count(&gradient.declaration()), 1);
}

#[test]
fn typed_markup_is_text() {
    let markup = "<img src=x onerror=alert(1)>";
    let mut gradient = Gradient::default();
    gradient.set_color(1, markup);
    let page = render(gradient);
    assert!(page.attrs("src").iter().all(|src| !src.contains("onerror")));
    assert_eq!(
        page.count(
            "background: linear-gradient(135deg, #667eea 0%, <img src=x onerror=alert(1)> 100%);"
        ),
        1
    );
}
