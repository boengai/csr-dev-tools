//! The cases of `color-palette.spec.ts` for the five harmonies.

use super::*;

mod complementary_palette {
    use super::*;

    #[test]
    fn should_return_5_colors() {
        assert_eq!(complementary(BASE).unwrap().len(), 5);
    }

    #[test]
    fn should_have_the_base_color_as_the_first_swatch() {
        close(complementary(BASE).unwrap()[0].hsl.h, 217.0);
    }

    #[test]
    fn should_include_a_complement_at_hue_plus_180() {
        close(complementary(BASE).unwrap()[2].hsl.h, 37.0); // 217+180=397 -> 37
    }

    #[test]
    fn should_include_lightness_variants_for_padding_to_5() {
        let palette = complementary(BASE).unwrap();
        close(palette[1].hsl.l, BASE.l - 15.0);
        close(palette[3].hsl.l, BASE.l - 15.0);
        close(palette[4].hsl.l, BASE.l + 15.0);
    }
}

mod analogous_palette {
    use super::*;

    #[test]
    fn should_return_5_colors() {
        assert_eq!(analogous(BASE).unwrap().len(), 5);
    }

    #[test]
    fn should_have_the_base_color_as_the_middle_swatch() {
        close(analogous(BASE).unwrap()[2].hsl.h, 217.0);
    }

    #[test]
    fn should_space_hues_at_minus_60_minus_30_0_plus_30_plus_60_from_base() {
        let palette = analogous(BASE).unwrap();
        for (color, hue) in palette.iter().zip([157.0, 187.0, 217.0, 247.0, 277.0]) {
            close(color.hsl.h, hue);
        }
    }

    #[test]
    fn should_preserve_saturation_and_lightness_for_all_colors() {
        for color in analogous(BASE).unwrap() {
            close(color.hsl.s, BASE.s);
            close(color.hsl.l, BASE.l);
        }
    }
}

mod triadic_palette {
    use super::*;

    #[test]
    fn should_return_5_colors() {
        assert_eq!(triadic(BASE).unwrap().len(), 5);
    }

    #[test]
    fn should_have_3_primary_colors_at_120_degree_intervals() {
        let palette = triadic(BASE).unwrap();
        close(palette[0].hsl.h, 217.0);
        close(palette[1].hsl.h, 337.0); // 217+120
        close(palette[3].hsl.h, 97.0); // 217+240=457 -> 97
    }

    #[test]
    fn should_pad_with_lightness_variants_to_reach_5_colors() {
        let palette = triadic(BASE).unwrap();
        close(palette[2].hsl.l, BASE.l + 15.0);
        close(palette[4].hsl.l, BASE.l + 15.0);
    }
}

mod split_complementary_palette {
    use super::*;

    #[test]
    fn should_return_5_colors() {
        assert_eq!(split_complementary(BASE).unwrap().len(), 5);
    }

    #[test]
    fn should_have_base_at_position_0_and_split_complements_at_150_210_degrees() {
        let palette = split_complementary(BASE).unwrap();
        close(palette[0].hsl.h, 217.0);
        close(palette[1].hsl.h, 7.0); // 217+150=367 -> 7
        close(palette[3].hsl.h, 67.0); // 217+210=427 -> 67
    }

    #[test]
    fn should_pad_with_lightness_variants() {
        let palette = split_complementary(BASE).unwrap();
        close(palette[2].hsl.l, BASE.l + 15.0);
        close(palette[4].hsl.l, BASE.l + 15.0);
    }
}

mod monochromatic_palette {
    use super::*;

    #[test]
    fn should_return_5_colors() {
        assert_eq!(monochromatic(BASE).unwrap().len(), 5);
    }

    #[test]
    fn should_preserve_hue_and_saturation_across_all_colors() {
        for color in monochromatic(BASE).unwrap() {
            close(color.hsl.h, 217.0);
            close(color.hsl.s, BASE.s);
        }
    }

    #[test]
    fn should_vary_lightness_at_15_30_50_70_85_percent() {
        let palette = monochromatic(BASE).unwrap();
        for (color, lightness) in palette.iter().zip([15.0, 30.0, 50.0, 70.0, 85.0]) {
            close(color.hsl.l, lightness);
        }
    }
}

mod edge_cases {
    use super::*;

    #[test]
    fn should_handle_black() {
        let palette = complementary(hsl(0.0, 0.0, 0.0)).unwrap();
        assert_eq!(palette.len(), 5);
        // 0-15 clamps to 0.
        assert!(palette[1].hsl.l.abs() < f64::EPSILON);
        assert_eq!(palette[1].hex, "#000000");
    }

    #[test]
    fn should_handle_white() {
        let palette = complementary(hsl(0.0, 0.0, 100.0)).unwrap();
        assert_eq!(palette.len(), 5);
        // 100+15 clamps to 100.
        assert!((palette[4].hsl.l - 100.0).abs() < f64::EPSILON);
        assert_eq!(palette[4].hex, "#ffffff");
    }

    #[test]
    fn should_handle_pure_red() {
        let palette = complementary(hsl(0.0, 100.0, 50.0)).unwrap();
        close(palette[0].hsl.h, 0.0);
        close(palette[2].hsl.h, 180.0);
        assert_eq!(palette[0].hex, "#ff0000");
        assert_eq!(palette[2].hex, "#00ffff");
    }

    #[test]
    fn should_handle_pure_green() {
        let palette = triadic(hsl(120.0, 100.0, 50.0)).unwrap();
        close(palette[0].hsl.h, 120.0);
        close(palette[1].hsl.h, 240.0);
        close(palette[3].hsl.h, 0.0);
    }

    #[test]
    fn should_handle_pure_blue() {
        let palette = analogous(hsl(240.0, 100.0, 50.0)).unwrap();
        close(palette[0].hsl.h, 180.0); // 240-60
        close(palette[4].hsl.h, 300.0); // 240+60
    }

    #[test]
    fn should_handle_hue_wrapping_at_360_degrees() {
        let palette = analogous(hsl(350.0, 100.0, 50.0)).unwrap();
        close(palette[3].hsl.h, 20.0); // 350+30=380 -> 20
        close(palette[4].hsl.h, 50.0); // 350+60=410 -> 50
    }
}

/// Where the spec's closeness is not tight enough: the colours themselves.
mod the_colours_written {
    use super::*;

    fn hexes(colors: Result<Vec<PaletteColor>, String>) -> Vec<String> {
        colors.unwrap().into_iter().map(|color| color.hex).collect()
    }

    #[test]
    fn complementary_is_the_base_a_darker_base_the_opposite_and_it_darker_and_lighter() {
        let base = hex_to_hsl("#3b82f6").unwrap();
        assert_eq!(
            hexes(complementary(base)),
            ["#3b82f6", "#0a59da", "#f6af3b", "#da8b0a", "#f9cd84"]
        );
    }

    #[test]
    fn analogous_is_two_each_side_of_the_base() {
        let base = hex_to_hsl("#3b82f6").unwrap();
        assert_eq!(
            hexes(analogous(base)),
            ["#3bf6af", "#3bdff6", "#3b82f6", "#513bf6", "#af3bf6"]
        );
    }

    #[test]
    fn triadic_split_complementary_and_monochromatic() {
        let base = hex_to_hsl("#3b82f6").unwrap();
        assert_eq!(
            hexes(triadic(base)),
            ["#3b82f6", "#f63b82", "#f984b1", "#82f63b", "#b1f984"]
        );
        assert_eq!(
            hexes(split_complementary(base)),
            ["#3b82f6", "#f6513b", "#f99284", "#dff63b", "#ebf984"]
        );
        assert_eq!(
            hexes(monochromatic(base)),
            ["#031e49", "#073c92", "#0b64f4", "#6da2f8", "#b6d0fc"]
        );
    }
}
