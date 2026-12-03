//! Every case of `main`'s `src/utils/css-grid.spec.ts`, and what the handlers
//! of `GridPlayground.tsx` do to the numbers. The differential test against
//! `main`'s own function is `tests/javascript.rs`.

use super::*;

/// `{ ...DEFAULT_GRID_CONTAINER, … }` with the templates replaced.
fn templates(columns: &str, rows: &str) -> Grid {
    Grid::new(columns, rows, Align::Stretch, Align::Stretch)
}

/// A grid with the gap typed in, as the slider hands it over.
fn gap(text: &str) -> Grid {
    let mut grid = Grid::default();
    grid.set_gap(text);
    grid
}

fn items(text: &str) -> Grid {
    let mut grid = Grid::default();
    grid.set_items(text);
    grid
}

mod css {
    use super::*;

    #[test]
    fn generates_default_grid_css() {
        let css = Grid::default().css();
        assert!(css.contains("display: grid;"));
        assert!(css.contains("grid-template-columns: 1fr 1fr 1fr;"));
        assert!(css.contains("grid-template-rows: auto auto;"));
        assert!(css.contains("gap: 8px;"));
        assert!(css.contains("justify-items: stretch;"));
        assert!(css.contains("align-items: stretch;"));
    }

    #[test]
    fn the_default_is_one_declaration_to_a_line() {
        assert_eq!(
            Grid::default().css(),
            "display: grid;\ngrid-template-columns: 1fr 1fr 1fr;\ngrid-template-rows: auto auto;\ngap: 8px;\njustify-items: stretch;\nalign-items: stretch;"
        );
    }

    #[test]
    fn uses_custom_columns_and_rows() {
        let css = templates("200px 1fr", "100px auto").css();
        assert!(css.contains("grid-template-columns: 200px 1fr;"));
        assert!(css.contains("grid-template-rows: 100px auto;"));
    }

    #[test]
    fn applies_gap_value() {
        assert!(gap("16").css().contains("gap: 16px;"));
    }

    #[test]
    fn applies_alignment_options() {
        let grid = Grid::new("1fr 1fr 1fr", "auto auto", Align::End, Align::Center);
        let css = grid.css();
        assert!(css.contains("justify-items: end;"));
        assert!(css.contains("align-items: center;"));
    }

    #[test]
    fn a_template_loses_the_characters_that_could_close_a_rule() {
        let css = templates("1fr; } body { x: <b>\\", "a;{}\\<>b").css();
        assert!(css.contains("grid-template-columns: 1fr  body  x: b;"));
        assert!(css.contains("grid-template-rows: ab;"));
        assert_eq!(css.lines().count(), 6);
    }

    #[test]
    fn a_line_break_in_a_template_is_kept_as_typed() {
        // `main` cuts only the six characters; a newline is not one of them.
        let css = templates("1fr\n2fr", "").css();
        assert!(css.contains("grid-template-columns: 1fr\n2fr;"));
        assert!(css.contains("grid-template-rows: ;"));
    }

    #[test]
    fn a_nan_gap_is_written_as_main_writes_it() {
        assert!(gap("-").css().contains("gap: NaNpx;"));
    }
}

mod defaults {
    use super::*;

    #[test]
    fn the_default_container_has_the_expected_values() {
        let grid = Grid::default();
        assert_eq!(grid.columns, "1fr 1fr 1fr");
        assert_eq!(grid.rows, "auto auto");
        assert_eq!(grid.gap_text(), "8");
        assert_eq!(grid.justify_items, Align::Stretch);
        assert_eq!(grid.align_items, Align::Stretch);
    }

    #[test]
    fn the_playground_starts_with_six_items() {
        assert_eq!(Grid::default().items_text(), "6");
        assert_eq!(Grid::default().item_count(), 6);
    }
}

mod gap_slider {
    use super::*;

    #[test]
    fn is_labelled_with_its_pixels() {
        assert_eq!(Grid::default().gap_label(), "Gap: 8px");
        assert_eq!(gap("48").gap_label(), "Gap: 48px");
    }

    #[test]
    fn an_empty_box_is_zero() {
        let grid = gap("");
        assert_eq!(grid.gap_text(), "0");
        assert_eq!(grid.gap_label(), "Gap: 0px");
    }

    #[test]
    fn a_lone_minus_is_nan_and_is_kept() {
        let grid = gap("-");
        assert_eq!(grid.gap_text(), "NaN");
        assert_eq!(grid.gap_label(), "Gap: NaNpx");
    }

    #[test]
    fn a_number_outside_the_slider_is_kept() {
        assert_eq!(gap("-5").gap_css(), "-5px");
        assert_eq!(gap("500").gap_css(), "500px");
        assert_eq!(gap("1e21").gap_css(), "1e+21px");
    }

    #[test]
    fn the_range_is_zero_to_48() {
        assert_eq!(GAP_RANGE, (0.0, 48.0));
    }
}

mod item_slider {
    use super::*;

    #[test]
    fn is_labelled_with_its_count() {
        assert_eq!(Grid::default().items_label(), "Items: 6");
        assert_eq!(items("12").items_label(), "Items: 12");
    }

    #[test]
    fn draws_as_many_items_as_it_holds() {
        for count in 1..=12 {
            assert_eq!(items(&count.to_string()).item_count(), count);
        }
    }

    #[test]
    fn an_empty_box_is_no_items_and_zero() {
        let grid = items("");
        assert_eq!(grid.items_label(), "Items: 0");
        assert_eq!(grid.item_count(), 0);
    }

    #[test]
    fn a_lone_minus_is_nan_and_no_items() {
        let grid = items("-");
        assert_eq!(grid.items_label(), "Items: NaN");
        assert_eq!(grid.item_count(), 0);
    }

    #[test]
    fn a_negative_count_is_no_items() {
        assert_eq!(items("-3").item_count(), 0);
        assert_eq!(items("-3").items_label(), "Items: -3");
        assert_eq!(items("-Infinity").item_count(), 0);
    }

    #[test]
    fn a_fraction_draws_its_whole_items() {
        assert_eq!(items("2.9").item_count(), 2);
        assert_eq!(items("0.5").item_count(), 0);
    }

    #[test]
    fn a_huge_count_draws_no_more_than_the_most() {
        assert_eq!(items("1000").item_count(), 1000);
        assert_eq!(items("1001").item_count(), 1000);
        assert_eq!(items("1e9").item_count(), 1000);
        assert_eq!(items("1e400").item_count(), 1000);
        assert_eq!(items("Infinity").item_count(), 1000);
        assert_eq!(items("1e9").items_label(), "Items: 1000000000");
    }

    #[test]
    fn the_range_is_one_to_twelve() {
        assert_eq!(ITEMS_RANGE, (1.0, 12.0));
    }
}

mod selects {
    use super::*;

    #[test]
    fn offer_start_center_end_and_stretch_in_that_order() {
        let values = Align::ALL.map(Align::value);
        assert_eq!(values, ["start", "center", "end", "stretch"]);
    }

    #[test]
    fn a_value_names_its_option_and_nothing_else_does() {
        for align in Align::ALL {
            assert_eq!(Align::from_value(align.value()), Some(align));
        }
        assert_eq!(Align::from_value("Start"), None);
        assert_eq!(Align::from_value(""), None);
        assert_eq!(Align::from_value("flex-start"), None);
    }

    #[test]
    fn stretch_is_the_default() {
        assert_eq!(Align::default(), Align::Stretch);
    }
}

mod colours {
    use super::*;

    #[test]
    fn the_items_take_the_ten_colours_in_turn() {
        assert_eq!(item_color(0), "#ef4444");
        assert_eq!(item_color(4), "#3b82f6");
        assert_eq!(item_color(9), "#f43f5e");
        assert_eq!(item_color(10), "#ef4444");
        assert_eq!(item_color(11), "#f97316");
        assert_eq!(item_color(999), "#f43f5e");
    }
}
