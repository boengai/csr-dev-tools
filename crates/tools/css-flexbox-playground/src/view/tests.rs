//! What `main`'s `FlexboxPlayground.tsx` draws that the state decides.

mod page;

use page::render;

use super::*;
use logic_css_flexbox::{Align, Direction, Justify, Wrap};

/// A state after the visitor clicked item `index`.
fn selecting(index: usize) -> Flexbox {
    let mut flexbox = Flexbox::default();
    flexbox.toggle(index);
    flexbox
}

#[test]
fn the_page_has_the_controls_named_as_main_names_them() {
    let page = render(Flexbox::default());
    let names = page.attrs("aria-label");
    for name in [
        "Flex direction",
        "Justify content",
        "Align items",
        "Flex wrap",
    ] {
        assert_eq!(names.iter().filter(|n| **n == name).count(), 1, "{name}");
    }
    for text in ["Gap", "Items: 3", "+", "\u{2212}"] {
        assert_eq!(page.count(text), 1, "{text}");
    }
}

#[test]
fn the_selects_show_the_keywords_the_state_holds() {
    let mut flexbox = Flexbox::default();
    flexbox.direction = Direction::ColumnReverse;
    flexbox.justify_content = Justify::SpaceEvenly;
    flexbox.align_items = Align::Baseline;
    flexbox.wrap = Wrap::Reverse;
    let page = render(flexbox);
    for keyword in ["column-reverse", "space-evenly", "baseline", "wrap-reverse"] {
        assert_eq!(page.count(keyword), 1, "{keyword}");
    }
    let page = render(Flexbox::default());
    for keyword in ["row", "flex-start", "stretch", "nowrap"] {
        assert_eq!(page.count(keyword), 1, "{keyword}");
    }
}

#[test]
fn the_gap_slider_runs_from_zero_to_64_and_shows_the_gap() {
    let page = render(Flexbox::default());
    assert_eq!(page.attrs("min"), ["0", "0"], "a range and a box");
    assert_eq!(page.attrs("max"), ["64", "64"]);
    assert!(page.attrs("value").contains(&"8"));
    let mut huge = Flexbox::default();
    huge.set_gap("500");
    assert!(render(huge).attrs("value").contains(&"500"));
}

#[test]
fn the_preview_has_a_button_for_each_item_numbered_from_one_and_none_selected() {
    let page = render(Flexbox::default());
    for number in 1..=3 {
        assert_eq!(page.count(&number.to_string()), 1, "{number}");
        assert!(
            page.attrs("aria-label")
                .contains(&format!("Item {number}").as_str())
        );
    }
    assert_eq!(page.count("4"), 0);
    assert_eq!(page.attrs("aria-pressed"), ["false", "false", "false"]);
    assert_eq!(
        page.attrs("data-state")[..3],
        ["inactive", "inactive", "inactive"]
    );
    assert_eq!(page.count("Item 1"), 0, "no panel before a click");
}

#[test]
fn the_items_wear_the_ten_colours_in_turn() {
    let mut flexbox = Flexbox::default();
    for _ in 0..9 {
        flexbox.add_item();
    }
    let page = render(flexbox);
    let colours = page.properties_named("background-color");
    assert_eq!(colours.len(), 10);
    assert_eq!(colours[0], "#ef4444");
    assert_eq!(colours[9], "#f43f5e");
    assert_eq!(page.count("10"), 1, "the last item");
    assert_eq!(page.count("Items: 10"), 1);
}

/// The page's `disabled` attributes come copy button first, then the remove
/// button and the add button, which are the two this reads.
fn chips(flexbox: Flexbox) -> Vec<String> {
    let page = render(flexbox);
    page.attrs("disabled")[1..3]
        .iter()
        .map(|state| (*state).to_owned())
        .collect()
}

#[test]
fn the_add_button_is_off_at_ten_items_and_the_remove_button_at_three() {
    assert_eq!(chips(Flexbox::default()), ["true", "false"]);
    let mut flexbox = Flexbox::default();
    flexbox.add_item();
    assert_eq!(chips(flexbox.clone()), ["false", "false"]);
    for _ in 0..6 {
        flexbox.add_item();
    }
    assert_eq!(flexbox.items().len(), 10);
    assert_eq!(chips(flexbox), ["false", "true"]);
}

#[test]
fn a_selected_item_is_pressed_and_has_its_panel_with_three_sliders() {
    let page = render(selecting(1));
    assert_eq!(page.attrs("aria-pressed"), ["false", "true", "false"]);
    assert_eq!(
        page.attrs("data-state")[..3],
        ["inactive", "active", "inactive"]
    );
    assert_eq!(page.count("Item 2"), 1);
    for label in ["flex-grow", "flex-shrink", "order"] {
        assert_eq!(page.count(label), 1, "{label}");
    }
    let (mut min, mut max) = (page.attrs("min"), page.attrs("max"));
    min.sort_unstable();
    max.sort_unstable();
    assert_eq!(min, ["-10", "-10", "0", "0", "0", "0", "0", "0"]);
    assert_eq!(max, ["10", "10", "10", "10", "10", "10", "64", "64"]);
}

#[test]
fn the_panel_shows_the_numbers_of_the_selected_item() {
    let mut flexbox = selecting(2);
    flexbox.set_item(2, Field::Grow, "4");
    flexbox.set_item(2, Field::Order, "-3");
    let page = render(flexbox);
    assert_eq!(page.count("Item 3"), 1);
    let values = page.attrs("value");
    for shown in ["4", "1", "-3"] {
        assert!(values.contains(&shown), "{shown} in {values:?}");
    }
}

#[test]
fn the_output_is_the_css_with_a_copy_button_for_it() {
    let flexbox = Flexbox::default();
    let page = render(flexbox.clone());
    assert_eq!(page.count(&flexbox.css()), 1);
    assert_eq!(page.count("CSS Output"), 1);
    assert!(
        page.attrs("aria-label")
            .contains(&"Copy CSS flexbox to clipboard")
    );
}

#[test]
fn the_preview_wears_the_container_and_each_item_as_style_properties() {
    let mut flexbox = Flexbox::default();
    flexbox.set_item(0, Field::Grow, "2");
    flexbox.set_item(0, Field::Order, "-1");
    let page = render(flexbox);
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    let container: Vec<_> = properties
        .iter()
        .filter(|(name, _)| {
            !["background-color", "flex-grow", "flex-shrink", "order"].contains(name)
        })
        .collect();
    assert_eq!(
        container,
        [
            &("align-items", "stretch"),
            &("flex-direction", "row"),
            &("flex-wrap", "nowrap"),
            &("gap", "8px"),
            &("justify-content", "flex-start"),
        ]
    );
    assert_eq!(page.properties_named("flex-grow"), ["2", "0", "0"]);
    assert_eq!(page.properties_named("flex-shrink"), ["1", "1", "1"]);
    assert_eq!(page.properties_named("order"), ["-1", "0", "0"]);
}

/// ADR-0034 §11: the preview's values are style properties, which the browser
/// parses as values, and never a `style` string, which it would read as CSS.
/// The Tool has no free text: a select takes one of its keywords, and a box
/// takes a number, so text that tries to close a rule changes nothing.
#[test]
fn text_that_breaks_out_of_a_value_changes_nothing_and_is_never_a_style_string() {
    let evil = "1px; background-image: url(https://example.com/x)\" onload=\"alert(1)";
    let mut flexbox = Flexbox::default();
    flexbox.set_gap(evil);
    flexbox.set_item(0, Field::Grow, evil);
    flexbox.set_item(1, Field::Order, "}</style><img src=x onerror=alert(1)>");
    assert_eq!(Direction::from_value("row; color: red"), None);
    assert_eq!(flexbox, Flexbox::default());
    let page = render(flexbox);
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    assert!(
        properties
            .iter()
            .all(|(name, _)| *name != "background-image")
    );
    assert!(properties.contains(&("gap", "8px")));
}

/// Numbers that are not plain, as `Number` reads them, are still only a value of
/// their own property.
#[test]
fn an_odd_number_is_written_as_main_writes_it_in_its_property() {
    let mut flexbox = Flexbox::default();
    flexbox.set_gap("1e21");
    flexbox.set_item(0, Field::Grow, "0x10");
    flexbox.set_item(1, Field::Order, "-0");
    flexbox.set_item(2, Field::Shrink, "1.5");
    let page = render(flexbox);
    assert!(page.style().0.contains(&("gap", "1e+21px")));
    assert_eq!(page.properties_named("flex-grow"), ["16", "0", "0"]);
    assert_eq!(page.properties_named("order"), ["0", "0", "0"]);
    assert_eq!(page.properties_named("flex-shrink"), ["1", "1", "1.5"]);
}

#[test]
fn a_negative_gap_is_a_value_the_browser_drops_and_the_css_clamps() {
    let mut flexbox = Flexbox::default();
    flexbox.set_gap("-5");
    let page = render(flexbox);
    assert!(page.style().0.contains(&("gap", "-5px")));
    assert_eq!(page.count("  gap: 0px;"), 0, "inside the one block of text");
    assert!(page.texts.iter().any(|text| text.contains("  gap: 0px;")));
}
