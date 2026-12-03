//! `main`'s `src/utils/color-palette.spec.ts`, case by case, and what the
//! Tool's `generate` adds to it. The five harmonies' cases are in `harmonies`.

mod harmonies;

use super::*;

/// `~#3b82f6`: the base colour of the spec.
const BASE: Hsl = Hsl {
    h: 217.0,
    l: 59.8,
    s: 91.18,
};

/// `toBeCloseTo(expected, 0)`: within half a unit.
#[track_caller]
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{actual} is not close to {expected}"
    );
}

fn hsl(h: f64, s: f64, l: f64) -> Hsl {
    Hsl { h, s, l }
}

mod orchestrator {
    use super::*;

    fn five(key: &str) {
        let harmony = Harmony::from_key(key).unwrap();
        assert_eq!(generate_palette("#3b82f6", harmony).unwrap().len(), 5);
    }

    #[test]
    fn should_generate_complementary_palette_from_hex_input() {
        five("complementary");
    }

    #[test]
    fn should_generate_analogous_palette_from_hex_input() {
        five("analogous");
    }

    #[test]
    fn should_generate_triadic_palette_from_hex_input() {
        five("triadic");
    }

    #[test]
    fn should_generate_split_complementary_palette_from_hex_input() {
        five("split-complementary");
    }

    #[test]
    fn should_generate_monochromatic_palette_from_hex_input() {
        five("monochromatic");
    }

    #[test]
    fn should_include_hex_rgb_and_hsl_in_each_palette_color() {
        for color in generate_palette("#3b82f6", Harmony::Analogous).unwrap() {
            let digits = color.hex.strip_prefix('#').unwrap();
            assert!(
                digits.len() == 6
                    && digits
                        .bytes()
                        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
                "{}",
                color.hex
            );
            let channels = color
                .rgb
                .strip_prefix("rgb(")
                .and_then(|rest| rest.strip_suffix(')'))
                .unwrap();
            let channels: Vec<_> = channels.split(", ").collect();
            assert_eq!(channels.len(), 3, "{}", color.rgb);
            assert!(channels.iter().all(|c| c.parse::<u8>().is_ok()));
            assert!(color.hsl.h >= 0.0 && color.hsl.s >= 0.0 && color.hsl.l >= 0.0);
        }
    }

    /// The base colour is read as `main`'s `hexToHsl` reads it: through the
    /// text `logic-color` writes, to two decimals.
    #[test]
    fn the_base_colour_is_the_hsl_logic_color_writes_to_two_decimals() {
        let base = hex_to_hsl("#3b82f6").unwrap();
        assert_eq!((base.h, base.s, base.l), (217.22, 91.22, 59.8));
        let first = &generate_palette("#3b82f6", Harmony::Complementary).unwrap()[0];
        assert_eq!(first.hex, "#3b82f6");
        assert_eq!(first.rgb, "rgb(59, 130, 246)");
    }
}

mod edge_cases {
    use super::*;

    #[test]
    fn should_handle_3_digit_hex_input() {
        let palette = generate_palette("#f00", Harmony::Complementary).unwrap();
        assert_eq!(palette.len(), 5);
        close(palette[0].hsl.h, 0.0);
    }
}

mod css {
    use super::*;

    fn lines(hex: &str, harmony: Harmony) -> Vec<String> {
        let palette = generate_palette(hex, harmony).unwrap();
        format_palette_as_css(&palette)
            .split('\n')
            .map(str::to_owned)
            .collect()
    }

    /// `^--palette-N: #[0-9a-f]{6};$`
    fn is_property(line: &str, number: usize) -> bool {
        let value = line.strip_prefix(&format!("--palette-{number}: #"));
        value
            .and_then(|rest| rest.strip_suffix(';'))
            .is_some_and(|digits| {
                digits.len() == 6
                    && digits
                        .bytes()
                        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
            })
    }

    #[test]
    fn should_generate_valid_css_custom_properties() {
        let lines = lines("#3b82f6", Harmony::Analogous);
        assert_eq!(lines.len(), 5);
        assert!(is_property(&lines[0], 1), "{}", lines[0]);
        assert!(is_property(&lines[4], 5), "{}", lines[4]);
    }

    #[test]
    fn should_use_lowercase_hex_values() {
        let palette = generate_palette("#FF0000", Harmony::Monochromatic).unwrap();
        assert!(!format_palette_as_css(&palette).contains(|c| matches!(c, 'A'..='F')));
    }

    #[test]
    fn should_number_palettes_starting_from_1() {
        let palette = generate_palette("#3b82f6", Harmony::Triadic).unwrap();
        let css = format_palette_as_css(&palette);
        assert!(css.contains("--palette-1:"));
        assert!(css.contains("--palette-5:"));
        assert!(!css.contains("--palette-0:"));
        assert!(!css.contains("--palette-6:"));
    }

    #[test]
    fn no_colours_are_no_css() {
        assert_eq!(format_palette_as_css(&[]), "");
    }
}

mod invalid_input_handling {
    use super::*;

    #[test]
    fn should_throw_on_invalid_hex_input() {
        assert!(generate_palette("not-a-color", Harmony::Analogous).is_err());
    }

    #[test]
    fn should_throw_on_empty_string_input() {
        assert!(generate_palette("", Harmony::Analogous).is_err());
    }
}

/// What `ColorPaletteGenerator.tsx`'s `generate` does with the typed text.
mod the_typed_hex {
    use super::*;

    fn invalid(text: &str) {
        let error = palette(text, Harmony::Analogous).unwrap_err();
        assert_eq!(error, "Enter a valid hex color (e.g., #3B82F6)", "{text:?}");
        assert_eq!(INVALID_HEX, error);
    }

    #[test]
    fn three_or_six_digits_with_or_without_a_hash_are_a_colour() {
        for text in ["#3b82f6", "3b82f6", "#f00", "f00", "#ABCDEF", "#aBc"] {
            assert_eq!(
                palette(text, Harmony::Triadic).unwrap().len(),
                5,
                "{text:?}"
            );
        }
    }

    #[test]
    fn the_whitespace_javascript_trims_goes() {
        for text in [" #f00", "#f00\n", "\u{feff}#f00\u{a0}", "\t#f00 \u{2028}"] {
            assert_eq!(palette(text, Harmony::Triadic).unwrap().len(), 5);
        }
        invalid("\u{85}#f00");
        invalid("# f00");
        invalid("#f 00");
    }

    #[test]
    fn anything_else_is_not() {
        for text in [
            "",
            "#",
            "#zzz",
            "not-a-color",
            "#ff",
            "#ffff",
            "#fffff",
            "#fffffff",
            "##fff",
            "#fff#",
            "0x3b82f6",
            "#ｆｆｆ",
            "#fffff\u{301}",
            "#12g",
            "rgb(1, 2, 3)",
        ] {
            invalid(text);
        }
    }

    /// A hue that two decimals round up to 360 is no colour, so the palette
    /// has none, as `main`'s `convertColor` throws.
    #[test]
    fn a_colour_that_cannot_be_written_back_is_the_same_error() {
        assert!(complementary(hsl(359.999, 50.0, 50.0)).is_err());
        assert!(analogous(hsl(359.999, 50.0, 50.0)).is_err());
        assert!(monochromatic(hsl(359.999, 50.0, 50.0)).is_err());
    }

    /// Each harmony's second colour is its own: the select does something.
    #[test]
    fn the_harmony_is_the_one_asked_for() {
        let seconds: Vec<_> = Harmony::ALL
            .iter()
            .map(|(harmony, ..)| palette("#3b82f6", *harmony).unwrap()[1].hex.clone())
            .collect();
        for (index, a) in seconds.iter().enumerate() {
            for b in &seconds[index + 1..] {
                assert_ne!(a, b, "two harmonies gave one second colour");
            }
        }
    }
}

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
