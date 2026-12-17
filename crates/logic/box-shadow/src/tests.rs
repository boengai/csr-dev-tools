//! Every case of `main`'s `src/utils/box-shadow.spec.ts`, and what the
//! handlers of `BoxShadowGenerator.tsx` do to the numbers. The differential
//! test against `main`'s own functions is `tests/javascript.rs`.

use super::*;

fn shadow(
    h: f64,
    v: f64,
    blur: f64,
    spread: f64,
    alpha: f64,
    color: &str,
    inset: bool,
) -> BoxShadow {
    BoxShadow {
        alpha,
        blur,
        color: color.to_owned(),
        h_offset: h,
        inset,
        spread,
        v_offset: v,
    }
}

mod hex_to_rgba {
    use super::*;

    #[test]
    fn black_hex_to_rgba() {
        assert_eq!(hex_to_rgba("#000000", 25.0), "rgba(0, 0, 0, 0.25)");
    }

    #[test]
    fn color_hex_to_rgba() {
        assert_eq!(hex_to_rgba("#ff5733", 50.0), "rgba(255, 87, 51, 0.5)");
    }

    #[test]
    fn three_char_hex() {
        assert_eq!(hex_to_rgba("#fff", 100.0), "rgba(255, 255, 255, 1)");
    }

    #[test]
    fn hex_without_hash() {
        assert_eq!(hex_to_rgba("ff0000", 75.0), "rgba(255, 0, 0, 0.75)");
    }

    #[test]
    fn zero_alpha() {
        assert_eq!(hex_to_rgba("#000000", 0.0), "rgba(0, 0, 0, 0)");
    }

    #[test]
    fn full_alpha() {
        assert_eq!(hex_to_rgba("#000000", 100.0), "rgba(0, 0, 0, 1)");
    }

    #[test]
    fn only_the_first_hash_goes() {
        assert_eq!(hex_to_rgba("##ff00", 100.0), "rgba(NaN, 240, 0, 1)");
    }

    #[test]
    fn text_that_is_no_colour_has_nan_channels_as_it_does_on_main() {
        assert_eq!(hex_to_rgba("", 50.0), "rgba(NaN, NaN, NaN, 0.5)");
        assert_eq!(hex_to_rgba("#zzzzzz", 50.0), "rgba(NaN, NaN, NaN, 0.5)");
        assert_eq!(hex_to_rgba("#12", 50.0), "rgba(18, NaN, NaN, 0.5)");
    }

    #[test]
    fn parse_int_reads_the_digits_it_starts_with() {
        // `parseInt("1g", 16)` is 1, and `parseInt("0x", 16)` is NaN.
        assert_eq!(hex_to_rgba("1g2g3g", 100.0), "rgba(1, 2, 3, 1)");
        assert_eq!(hex_to_rgba("0x0x0x", 100.0), "rgba(NaN, NaN, NaN, 1)");
        assert_eq!(hex_to_rgba("-f-f-f", 100.0), "rgba(-15, -15, -15, 1)");
        assert_eq!(hex_to_rgba("+f+f+f", 100.0), "rgba(15, 15, 15, 1)");
        assert_eq!(hex_to_rgba("-0-0-0", 100.0), "rgba(0, 0, 0, 1)");
        assert_eq!(hex_to_rgba(" f f f ", 100.0), "rgba(15, 15, 15, 1)");
    }

    #[test]
    fn three_units_are_counted_in_utf16() {
        // "a😀" is three units, so it is read as `#rgb`: "aa" and two halves of a pair.
        assert_eq!(hex_to_rgba("a😀", 100.0), "rgba(170, NaN, NaN, 1)");
        // "😀" is two units, a pair that is no digit, and "é" is one, with no green.
        assert_eq!(hex_to_rgba("😀", 100.0), "rgba(NaN, NaN, NaN, 1)");
        assert_eq!(hex_to_rgba("éé", 100.0), "rgba(NaN, NaN, NaN, 1)");
    }

    #[test]
    fn alpha_is_rounded_to_two_places_with_halves_up() {
        assert_eq!(hex_to_rgba("#000", 12.5), "rgba(0, 0, 0, 0.13)");
        assert_eq!(hex_to_rgba("#000", -12.5), "rgba(0, 0, 0, -0.12)");
        assert_eq!(hex_to_rgba("#000", 33.0), "rgba(0, 0, 0, 0.33)");
        assert_eq!(hex_to_rgba("#000", 250.0), "rgba(0, 0, 0, 2.5)");
        assert_eq!(hex_to_rgba("#000", f64::NAN), "rgba(0, 0, 0, NaN)");
    }
}

mod css {
    use super::*;

    #[test]
    fn the_default_shadow() {
        assert_eq!(
            BoxShadow::default().css(),
            "4px 4px 8px 0px rgba(0, 0, 0, 0.25)"
        );
    }

    #[test]
    fn an_inset_shadow() {
        let inset = BoxShadow {
            inset: true,
            ..BoxShadow::default()
        };
        assert_eq!(inset.css(), "inset 4px 4px 8px 0px rgba(0, 0, 0, 0.25)");
    }

    #[test]
    fn zero_values() {
        assert_eq!(
            shadow(0.0, 0.0, 0.0, 0.0, 25.0, "#000000", false).css(),
            "0px 0px 0px 0px rgba(0, 0, 0, 0.25)"
        );
    }

    #[test]
    fn negative_offsets() {
        let moved = BoxShadow {
            h_offset: -10.0,
            v_offset: -5.0,
            ..BoxShadow::default()
        };
        assert_eq!(moved.css(), "-10px -5px 8px 0px rgba(0, 0, 0, 0.25)");
    }

    #[test]
    fn negative_spread() {
        let spread = BoxShadow {
            spread: -2.0,
            ..BoxShadow::default()
        };
        assert_eq!(spread.css(), "4px 4px 8px -2px rgba(0, 0, 0, 0.25)");
    }

    #[test]
    fn a_colour_with_alpha() {
        let red = BoxShadow {
            alpha: 80.0,
            color: "#ff0000".to_owned(),
            ..BoxShadow::default()
        };
        assert_eq!(red.css(), "4px 4px 8px 0px rgba(255, 0, 0, 0.8)");
    }

    #[test]
    fn max_values() {
        assert_eq!(
            shadow(100.0, 100.0, 200.0, 100.0, 100.0, "#ffffff", false).css(),
            "100px 100px 200px 100px rgba(255, 255, 255, 1)"
        );
    }

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        let odd = shadow(-0.0, 1e21, 1.5, 1e-7, 25.0, "#000", false);
        assert_eq!(odd.css(), "0px 1e+21px 1.5px 1e-7px rgba(0, 0, 0, 0.25)");
    }

    #[test]
    fn the_output_is_a_declaration() {
        assert_eq!(
            BoxShadow::default().declaration(),
            "box-shadow: 4px 4px 8px 0px rgba(0, 0, 0, 0.25);"
        );
    }
}

mod defaults {
    use super::*;

    #[test]
    fn the_default_shadow_has_the_expected_values() {
        assert_eq!(
            BoxShadow::default(),
            shadow(4.0, 4.0, 8.0, 0.0, 25.0, "#000000", false)
        );
    }
}

mod boxes {
    use super::*;

    #[test]
    fn each_slider_has_its_label_and_range() {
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
        let ranges = Field::ALL.map(Field::range);
        assert_eq!(
            ranges,
            [
                (-100.0, 100.0),
                (-100.0, 100.0),
                (0.0, 200.0),
                (-100.0, 100.0),
                (0.0, 100.0)
            ]
        );
    }

    #[test]
    fn a_number_typed_sets_its_field_and_no_other() {
        for field in Field::ALL {
            let mut state = BoxShadow::default();
            state.set(field, "-37");
            for other in Field::ALL {
                let want = if other == field {
                    "-37".to_owned()
                } else {
                    BoxShadow::default().text(other)
                };
                assert_eq!(state.text(other), want, "{field:?} {other:?}");
            }
            assert_eq!(state.color, "#000000");
            assert!(!state.inset);
        }
    }

    #[test]
    fn an_empty_box_is_zero_and_a_lone_minus_changes_nothing() {
        let mut state = BoxShadow::default();
        state.set(Field::Blur, "");
        assert_eq!(state.text(Field::Blur), "0");
        state.set(Field::Blur, "50");
        state.set(Field::Blur, "-");
        assert_eq!(state.text(Field::Blur), "50");
    }

    #[test]
    fn text_is_read_as_number_reads_it() {
        let mut state = BoxShadow::default();
        for (typed, shown) in [
            (" 12 ", "12"),
            ("1e2", "100"),
            ("0x10", "16"),
            ("1.5", "1.5"),
            ("-0", "0"),
            ("Infinity", "Infinity"),
        ] {
            state.set(Field::Spread, typed);
            assert_eq!(state.text(Field::Spread), shown, "{typed:?}");
        }
        state.set(Field::Spread, "7");
        state.set(Field::Spread, "abc");
        assert_eq!(state.text(Field::Spread), "7");
    }

    #[test]
    fn a_value_past_the_slider_is_kept() {
        let mut state = BoxShadow::default();
        state.set(Field::Alpha, "250");
        assert_eq!(state.css(), "4px 4px 8px 0px rgba(0, 0, 0, 2.5)");
    }

    #[test]
    fn the_box_shows_the_number_as_a_string() {
        assert_eq!(BoxShadow::default().text(Field::HOffset), "4");
        assert_eq!(BoxShadow::default().text(Field::Alpha), "25");
    }
}
