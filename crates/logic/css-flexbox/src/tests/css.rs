//! The CSS a state is written as, and the keywords it is written with.

use super::*;

#[test]
fn generates_default_container_css() {
    let css = Flexbox::default().container_css();
    assert!(css.contains("  display: flex;"));
    assert!(css.contains("  flex-direction: row;"));
    assert!(css.contains("  justify-content: flex-start;"));
    assert!(css.contains("  align-items: stretch;"));
    assert!(css.contains("  flex-wrap: nowrap;"));
    assert!(css.contains("  gap: 8px;"));
}

#[test]
fn the_container_is_one_declaration_to_a_line() {
    assert_eq!(
        Flexbox::default().container_css(),
        "  display: flex;\n  flex-direction: row;\n  justify-content: flex-start;\n  align-items: stretch;\n  flex-wrap: nowrap;\n  gap: 8px;"
    );
}

#[test]
fn generates_item_css() {
    let mut flexbox = Flexbox::default();
    item(&mut flexbox, 0, Field::Grow, "1");
    item(&mut flexbox, 0, Field::Shrink, "0");
    item(&mut flexbox, 0, Field::Order, "2");
    let css = flexbox.css();
    assert!(css.contains("  flex-grow: 1;"));
    assert!(css.contains("  flex-shrink: 0;"));
    assert!(css.contains("  order: 2;"));
    assert!(css.contains(".item-1 {\n  flex-grow: 1;\n  flex-shrink: 0;\n  order: 2;\n}"));
}

#[test]
fn generates_css_for_multiple_items() {
    let css = Flexbox::default().css();
    assert_eq!(css.matches(".item-").count(), 3);
    for number in 1..=3 {
        assert!(css.contains(&format!(".item-{number} {{")), "{number}");
    }
}

#[test]
fn the_page_shows_the_container_then_each_item_a_blank_line_apart() {
    let item = "  flex-grow: 0;\n  flex-shrink: 1;\n  order: 0;";
    assert_eq!(
        Flexbox::default().css(),
        format!(
            ".container {{\n{}\n}}\n\n.item-1 {{\n{item}\n}}\n\n.item-2 {{\n{item}\n}}\n\n.item-3 {{\n{item}\n}}",
            Flexbox::default().container_css()
        )
    );
}

#[test]
fn handles_column_direction() {
    let flexbox = Flexbox {
        direction: Direction::Column,
        ..Flexbox::default()
    };
    assert!(
        flexbox
            .container_css()
            .contains("  flex-direction: column;")
    );
}

#[test]
fn handles_space_between_justify() {
    let flexbox = Flexbox {
        justify_content: Justify::SpaceBetween,
        ..Flexbox::default()
    };
    assert!(
        flexbox
            .container_css()
            .contains("  justify-content: space-between;")
    );
}

#[test]
fn handles_zero_gap() {
    assert!(gap("0").container_css().contains("  gap: 0px;"));
}

#[test]
fn clamps_negative_gap_to_zero() {
    assert!(gap("-5").container_css().contains("  gap: 0px;"));
}

#[test]
fn every_keyword_is_written_as_its_option_is_called() {
    let words = |all: Vec<&str>| all.join(" ");
    assert_eq!(
        words(Direction::ALL.iter().map(|k| k.value()).collect()),
        "row column row-reverse column-reverse"
    );
    assert_eq!(
        words(Justify::ALL.iter().map(|k| k.value()).collect()),
        "flex-start center flex-end space-between space-around space-evenly"
    );
    assert_eq!(
        words(Align::ALL.iter().map(|k| k.value()).collect()),
        "flex-start center flex-end stretch baseline"
    );
    assert_eq!(
        words(Wrap::ALL.iter().map(|k| k.value()).collect()),
        "nowrap wrap wrap-reverse"
    );
}

#[test]
fn an_option_names_its_keyword_and_no_other_text_does() {
    assert_eq!(Wrap::from_value("wrap-reverse"), Some(Wrap::Reverse));
    assert_eq!(Align::from_value("baseline"), Some(Align::Baseline));
    assert_eq!(
        Justify::from_value("space-evenly"),
        Some(Justify::SpaceEvenly)
    );
    assert_eq!(
        Direction::from_value("row-reverse"),
        Some(Direction::RowReverse)
    );
    assert_eq!(Direction::from_value("Row"), None);
    assert_eq!(Wrap::from_value(""), None);
}
