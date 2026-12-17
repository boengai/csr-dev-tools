//! What `main`'s `GridPlayground.tsx` draws that the state decides.

mod page;

use page::render;

use super::*;
use logic_css_grid::Align;

fn typed(columns: &str, rows: &str) -> Grid {
    Grid::new(columns, rows, Align::Stretch, Align::Stretch)
}

#[test]
fn the_page_has_the_fields_labelled_as_main_labels_them() {
    let page = render(Grid::default());
    for label in [
        "Columns",
        "Rows",
        "Gap: 8px",
        "Justify Items",
        "Align Items",
        "Items: 6",
    ] {
        assert_eq!(page.count(label), 1, "{label}");
    }
    let names = page.attrs("name");
    assert!(names.contains(&"grid-columns"), "{names:?}");
    assert!(names.contains(&"grid-rows"), "{names:?}");
    let mut placeholders = page.attrs("placeholder");
    placeholders.sort_unstable();
    assert_eq!(placeholders, ["1fr 1fr 1fr", "auto auto"]);
}

#[test]
fn the_templates_are_shown_as_typed() {
    let page = render(typed("200px 1fr", "repeat(2, 50px)"));
    let values = page.attrs("value");
    assert!(values.contains(&"200px 1fr"), "{values:?}");
    assert!(values.contains(&"repeat(2, 50px)"), "{values:?}");
}

#[test]
fn the_sliders_run_from_zero_to_48_and_from_one_to_twelve() {
    let page = render(Grid::default());
    let (mut min, mut max) = (page.attrs("min"), page.attrs("max"));
    min.sort_unstable();
    max.sort_unstable();
    assert_eq!(
        min,
        ["0", "0", "1", "1"],
        "two sliders, a range and a box each"
    );
    assert_eq!(max, ["12", "12", "48", "48"]);
}

#[test]
fn the_selects_show_the_alignments() {
    let page = render(Grid::new("1fr", "auto", Align::End, Align::Stretch));
    assert_eq!(page.count("end"), 1);
    assert_eq!(page.count("stretch"), 1);
}

#[test]
fn the_preview_has_an_item_for_each_count_numbered_from_one() {
    let page = render(Grid::default());
    for number in 1..=6 {
        assert_eq!(page.count(&number.to_string()), 1, "{number}");
    }
    assert_eq!(page.count("7"), 0);
    let mut twelve = Grid::default();
    twelve.set_items("12");
    let page = render(twelve);
    assert_eq!(page.count("12"), 1, "the last item");
    assert_eq!(page.count("Items: 12"), 1);
    let mut none = Grid::default();
    none.set_items("");
    assert_eq!(render(none).count("1"), 0);
}

#[test]
fn a_huge_count_draws_no_more_than_a_thousand_items() {
    let mut grid = Grid::default();
    grid.set_items("1000000000");
    let page = render(grid);
    assert_eq!(page.attributes_named("background-color").len(), 1000);
    assert_eq!(page.count("1000"), 1);
    assert_eq!(page.count("Items: 1000000000"), 1);
}

#[test]
fn the_items_wear_the_ten_colours_in_turn() {
    let mut grid = Grid::default();
    grid.set_items("12");
    let page = render(grid);
    let colours = page.attributes_named("background-color");
    assert_eq!(colours.len(), 12);
    assert_eq!(colours[0], "#ef4444");
    assert_eq!(colours[9], "#f43f5e");
    assert_eq!(colours[10], "#ef4444");
}

#[test]
fn the_output_is_the_css_with_a_copy_button_for_it() {
    let page = render(Grid::default());
    assert_eq!(page.count(&Grid::default().css()), 1);
    assert_eq!(page.count("CSS"), 1);
    assert!(page.attrs("aria-label").contains(&"Copy CSS to clipboard"));
}

#[test]
fn the_preview_wears_the_grid_as_style_properties() {
    let page = render(Grid::default());
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    // `display: grid` is a constant, so it is in the template and not an edit.
    let container: Vec<_> = properties
        .iter()
        .filter(|(name, _)| *name != "background-color")
        .collect();
    assert_eq!(
        container,
        [
            &("align-items", "stretch"),
            &("gap", "8px"),
            &("grid-template-columns", "1fr 1fr 1fr"),
            &("grid-template-rows", "auto auto"),
            &("justify-items", "stretch"),
        ]
    );
}

/// ADR-0034 §11: the preview's templates are style properties, which the
/// browser parses as values, and never a `style` string, which it would read as
/// CSS. Text of the visitor's own gets no further than its property, even where
/// it asks to close the rule or open an attribute.
#[test]
fn text_that_breaks_out_of_a_value_is_a_style_property_and_never_a_style_string() {
    let evil = "1fr; background-image: url(https://example.com/x)\" onload=\"alert(1)";
    let rows = "}</style><img src=x onerror=alert(1)>";
    let grid = typed(evil, rows);
    let page = render(grid.clone());
    let (properties, strings) = page.style();
    assert_eq!(strings, Vec::<&str>::new());
    assert!(properties.contains(&("grid-template-columns", evil)));
    assert!(properties.contains(&("grid-template-rows", rows)));
    assert!(
        properties
            .iter()
            .all(|(name, _)| *name != "background-image")
    );
    // The copied CSS is text, with the characters that could close a rule cut,
    // so it stays six declarations.
    assert_eq!(page.count(&grid.css()), 1);
    assert_eq!(grid.css().lines().count(), 6);
    assert!(!grid.css().contains(['{', '}', '<', '>']));
}

#[test]
fn typed_markup_is_text() {
    let markup = "<img src=x onerror=alert(1)>";
    let page = render(typed(markup, markup));
    assert!(page.attrs("src").iter().all(|src| !src.contains("onerror")));
    assert_eq!(page.attrs("onerror"), Vec::<&str>::new());
}

#[test]
fn a_nan_gap_is_labelled_and_written_as_main_writes_it() {
    let mut grid = Grid::default();
    grid.set_gap("-");
    let page = render(grid);
    assert_eq!(page.count("Gap: NaNpx"), 1);
    assert!(page.style().0.contains(&("gap", "NaNpx")));
}
