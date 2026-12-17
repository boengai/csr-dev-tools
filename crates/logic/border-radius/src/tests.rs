//! Every case of `main`'s `src/utils/border-radius.spec.ts`, and what the
//! handlers of `BorderRadiusGenerator.tsx` do to the numbers. The differential
//! test against `main`'s own function is `tests/javascript.rs`.

use super::*;

/// `{ ...DEFAULT_BORDER_RADIUS, … }` with the four horizontal radii, in
/// `topLeft, topRight, bottomRight, bottomLeft` order, replaced.
fn horizontal(radii: [f64; 4]) -> BorderRadius {
    BorderRadius::new(false, radii, [8.0; 4])
}

mod css {
    use super::*;

    #[test]
    fn produces_default_value() {
        assert_eq!(BorderRadius::default().declaration(), "border-radius: 8px;");
    }

    #[test]
    fn collapses_all_same_to_single_value() {
        assert_eq!(horizontal([10.0; 4]).declaration(), "border-radius: 10px;");
    }

    #[test]
    fn handles_all_different_corners() {
        // topLeft 10, topRight 20, bottomRight 30, bottomLeft 40
        assert_eq!(
            horizontal([10.0, 20.0, 30.0, 40.0]).declaration(),
            "border-radius: 10px 20px 30px 40px;"
        );
    }

    #[test]
    fn collapses_two_value_shorthand_when_tl_equals_br_and_tr_equals_bl() {
        assert_eq!(
            horizontal([10.0, 20.0, 10.0, 20.0]).declaration(),
            "border-radius: 10px 20px;"
        );
    }

    #[test]
    fn handles_asymmetric_mode_with_slash_syntax() {
        let radius = BorderRadius::new(true, [10.0, 20.0, 30.0, 40.0], [5.0, 15.0, 25.0, 35.0]);
        assert_eq!(
            radius.declaration(),
            "border-radius: 10px 20px 30px 40px / 5px 15px 25px 35px;"
        );
    }

    #[test]
    fn collapses_asymmetric_when_h_equals_v() {
        let radius = BorderRadius {
            asymmetric: true,
            ..BorderRadius::default()
        };
        assert_eq!(radius.declaration(), "border-radius: 8px;");
    }

    #[test]
    fn handles_zero_values() {
        assert_eq!(horizontal([0.0; 4]).declaration(), "border-radius: 0px;");
    }

    #[test]
    fn handles_max_values() {
        assert_eq!(
            horizontal([100.0; 4]).declaration(),
            "border-radius: 100px;"
        );
    }

    #[test]
    fn collapses_asymmetric_all_same_h_and_v() {
        let radius = BorderRadius::new(true, [10.0; 4], [5.0; 4]);
        assert_eq!(radius.declaration(), "border-radius: 10px / 5px;");
    }

    #[test]
    fn handles_three_value_shorthand() {
        assert_eq!(
            horizontal([10.0, 20.0, 30.0, 20.0]).declaration(),
            "border-radius: 10px 20px 30px;"
        );
    }
}

mod collapsing {
    use super::*;

    #[test]
    fn each_shorthand_needs_its_own_equalities() {
        let css = |radii: [f64; 4]| horizontal(radii).css();
        // One value needs all four the same, two need top left = bottom right
        // and top right = bottom left, three need top right = bottom left.
        assert_eq!(css([1.0, 1.0, 1.0, 2.0]), "1px 1px 1px 2px");
        assert_eq!(css([2.0, 1.0, 1.0, 1.0]), "2px 1px 1px");
        assert_eq!(css([1.0, 2.0, 1.0, 1.0]), "1px 2px 1px 1px");
        assert_eq!(css([1.0, 2.0, 1.0, 3.0]), "1px 2px 1px 3px");
        assert_eq!(css([1.0, 2.0, 1.0, 2.0]), "1px 2px");
        assert_eq!(css([1.0, 2.0, 3.0, 2.0]), "1px 2px 3px");
        assert_eq!(css([1.0, 1.0, 2.0, 1.0]), "1px 1px 2px");
        assert_eq!(css([1.0, 2.0, 2.0, 1.0]), "1px 2px 2px 1px");
        assert_eq!(css([1.0, 2.0, 2.0, 2.0]), "1px 2px 2px");
    }

    #[test]
    fn the_slash_needs_one_corner_that_differs() {
        for corner in Corner::ALL {
            let mut radius = BorderRadius {
                asymmetric: true,
                ..BorderRadius::default()
            };
            assert_eq!(radius.css(), "8px");
            radius.set(corner, Axis::Vertical, "9");
            assert!(radius.css().contains(" / "), "{corner:?}");
        }
    }

    #[test]
    fn the_vertical_radii_count_only_while_asymmetric() {
        let mut radius = BorderRadius::default();
        radius.set(Corner::TopLeft, Axis::Vertical, "50");
        assert_eq!(radius.css(), "8px");
        radius.asymmetric = true;
        assert_eq!(radius.css(), "8px / 50px 8px 8px");
    }

    #[test]
    fn numbers_are_compared_and_written_as_javascript_does() {
        // -0 is 0, NaN is nothing's equal, and big and small numbers use exponents.
        assert_eq!(horizontal([-0.0, 0.0, -0.0, 0.0]).css(), "0px");
        let nan = f64::NAN;
        assert_eq!(horizontal([nan; 4]).css(), "NaNpx NaNpx NaNpx NaNpx");
        assert_eq!(
            BorderRadius::new(true, [nan; 4], [nan; 4]).css(),
            "NaNpx NaNpx NaNpx NaNpx / NaNpx NaNpx NaNpx NaNpx"
        );
        assert_eq!(
            horizontal([1e21, 1.5, 1e-7, 1e21]).css(),
            "1e+21px 1.5px 1e-7px 1e+21px"
        );
        assert_eq!(horizontal([f64::INFINITY; 4]).css(), "Infinitypx");
    }
}

mod defaults {
    use super::*;

    #[test]
    fn the_default_is_eight_everywhere_and_not_asymmetric() {
        let radius = BorderRadius::default();
        assert!(!radius.asymmetric);
        for corner in Corner::ALL {
            for axis in [Axis::Horizontal, Axis::Vertical] {
                assert_eq!(radius.text(corner, axis), "8");
            }
        }
        assert_eq!(radius, BorderRadius::new(false, [8.0; 4], [8.0; 4]));
    }
}

mod boxes {
    use super::*;

    #[test]
    fn the_corners_are_listed_clockwise_from_the_top_left() {
        assert_eq!(
            Corner::ALL.map(Corner::name),
            ["Top Left", "Top Right", "Bottom Right", "Bottom Left"]
        );
        assert_eq!(RANGE, (0.0, 100.0));
    }

    #[test]
    fn the_horizontal_label_gains_an_h_only_while_asymmetric() {
        let mut radius = BorderRadius::default();
        assert_eq!(radius.label(Corner::TopLeft, Axis::Horizontal), "Top Left");
        assert_eq!(radius.label(Corner::TopLeft, Axis::Vertical), "Top Left V");
        radius.asymmetric = true;
        assert_eq!(
            radius.label(Corner::BottomRight, Axis::Horizontal),
            "Bottom Right H"
        );
        assert_eq!(
            radius.label(Corner::BottomRight, Axis::Vertical),
            "Bottom Right V"
        );
    }

    #[test]
    fn a_number_typed_sets_its_radius_and_no_other() {
        for corner in Corner::ALL {
            for axis in [Axis::Horizontal, Axis::Vertical] {
                let mut radius = BorderRadius::default();
                radius.set(corner, axis, "37");
                for other in Corner::ALL {
                    for other_axis in [Axis::Horizontal, Axis::Vertical] {
                        let want = if (other, other_axis) == (corner, axis) {
                            "37"
                        } else {
                            "8"
                        };
                        assert_eq!(
                            radius.text(other, other_axis),
                            want,
                            "{corner:?} {axis:?} {other:?} {other_axis:?}"
                        );
                    }
                }
                assert!(!radius.asymmetric);
            }
        }
    }

    #[test]
    fn an_empty_box_is_zero_and_a_lone_minus_is_not_a_number() {
        let mut radius = BorderRadius::default();
        radius.set(Corner::TopRight, Axis::Horizontal, "");
        assert_eq!(radius.text(Corner::TopRight, Axis::Horizontal), "0");
        radius.set(Corner::TopRight, Axis::Horizontal, "-");
        assert_eq!(radius.text(Corner::TopRight, Axis::Horizontal), "NaN");
        assert_eq!(radius.css(), "8px NaNpx 8px 8px");
    }

    #[test]
    fn text_is_read_as_number_reads_it() {
        let mut radius = BorderRadius::default();
        for (typed, shown) in [
            (" 12 ", "12"),
            ("1e2", "100"),
            ("0x10", "16"),
            ("1.5", "1.5"),
            ("-0", "0"),
            ("Infinity", "Infinity"),
            ("abc", "NaN"),
        ] {
            radius.set(Corner::BottomLeft, Axis::Vertical, typed);
            assert_eq!(
                radius.text(Corner::BottomLeft, Axis::Vertical),
                shown,
                "{typed:?}"
            );
        }
    }

    #[test]
    fn a_value_past_the_slider_is_kept() {
        let mut radius = BorderRadius::default();
        radius.set(Corner::TopLeft, Axis::Horizontal, "250");
        assert_eq!(radius.css(), "250px 8px 8px");
    }
}
