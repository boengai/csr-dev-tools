//! What the swatch says, the harmonies as the select lists them, the hue, and
//! the number the HSL is written with.

use super::*;

mod the_swatch_says {
    use super::*;

    fn label(h: f64, s: f64, l: f64) -> String {
        PaletteColor {
            hex: String::new(),
            rgb: String::new(),
            hsl: hsl(h, s, l),
        }
        .hsl_label()
    }

    /// `Math.round`: halves go up.
    #[test]
    fn its_hsl_in_whole_numbers() {
        assert_eq!(label(217.22, 91.22, 59.8), "hsl(217 91% 60%)");
        assert_eq!(label(0.5, 1.5, 2.5), "hsl(1 2% 3%)");
        assert_eq!(label(0.49, 99.51, 100.0), "hsl(0 100% 100%)");
        assert_eq!(label(0.0, 0.0, 0.0), "hsl(0 0% 0%)");
    }
}

mod a_harmony {
    use super::*;

    #[test]
    fn is_saved_by_its_key_and_read_back_from_it() {
        for (harmony, key, _) in Harmony::ALL {
            assert_eq!(Harmony::from_key(key), Some(harmony));
            assert_eq!(harmony.key(), key);
            assert_eq!(
                serde_json::to_string(&harmony).unwrap(),
                format!("\"{key}\"")
            );
            assert_eq!(
                serde_json::from_str::<Harmony>(&format!("\"{key}\"")).unwrap(),
                harmony
            );
        }
        assert_eq!(Harmony::from_key("tetradic"), None);
        assert_eq!(Harmony::from_key("Analogous"), None);
        assert_eq!(Harmony::default(), Harmony::Analogous);
        assert!(serde_json::from_str::<Harmony>("\"tetradic\"").is_err());
    }

    #[test]
    fn lists_in_the_order_of_the_select() {
        let labels: Vec<_> = Harmony::ALL.iter().map(|(.., label)| *label).collect();
        assert_eq!(
            labels,
            [
                "Analogous",
                "Complementary",
                "Triadic",
                "Split-Complementary",
                "Monochromatic"
            ]
        );
    }
}

mod the_hue {
    use super::*;

    #[test]
    fn wraps_into_the_circle() {
        assert_eq!(normalize_hue(397.0), 37.0);
        assert_eq!(normalize_hue(-60.0), 300.0);
        assert_eq!(normalize_hue(0.0), 0.0);
        assert_eq!(normalize_hue(360.0), 0.0);
        assert_eq!(normalize_hue(-720.0), 0.0);
        assert_eq!(normalize_hue(359.5), 359.5);
    }
}

mod fixed_to_two_decimals {
    use super::*;

    /// `toFixed(2)`: halves go away from zero when they are exact.
    #[test]
    fn an_exact_half_rounds_away_from_zero() {
        for (value, text) in [
            (8.625, "8.63"),
            (0.125, "0.13"),
            (0.375, "0.38"),
            (99.875, "99.88"),
            (-0.125, "-0.13"),
            (-8.625, "-8.63"),
        ] {
            assert_eq!(fixed(value), text, "{value}");
        }
    }

    #[test]
    fn anything_else_is_written_as_rust_writes_it() {
        for (value, text) in [
            (0.0, "0.00"),
            (2.5, "2.50"),
            (0.25, "0.25"),
            (8.62, "8.62"),
            (59.8, "59.80"),
            (0.005, "0.01"),
            (0.015, "0.01"),
            (1.005, "1.00"),
            (359.994, "359.99"),
            (359.999, "360.00"),
            (-2.5, "-2.50"),
        ] {
            assert_eq!(fixed(value), text, "{value}");
        }
    }

    /// The saturation of the issue's example: `8.625` is `8.63`, so the base
    /// swatch is `#8b7474` and not `#8a7575`.
    #[test]
    fn a_halfway_saturation_gives_the_colour_main_gives() {
        let palette = monochromatic(hsl(0.0, 8.625, 50.0)).unwrap();
        assert_eq!(palette[2].hex, "#8b7474");
    }
}
