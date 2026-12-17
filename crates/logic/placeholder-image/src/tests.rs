//! `main`'s `src/utils/placeholder-image.spec.ts`, case by case. What the Tool
//! does with its boxes before it draws is in `boxes`, and the font in `font`.

mod boxes;
mod font;

use super::*;

/// `defaultOptions` of the spec.
fn default_options() -> Placeholder {
    Placeholder {
        bg_color: "#cccccc".to_owned(),
        height: 600,
        text: String::new(),
        text_color: "#666666".to_owned(),
        width: 800,
    }
}

fn with(edit: impl FnOnce(&mut Placeholder)) -> Placeholder {
    let mut options = default_options();
    edit(&mut options);
    options
}

/// The `font-size` of an SVG, which the spec reads with `/font-size="(\d+)"/`.
fn font_size_of(svg: &str) -> f64 {
    let (_, after) = svg.split_once(r#"font-size=""#).unwrap();
    after.split_once('"').unwrap().0.parse().unwrap()
}

mod generate_placeholder_svg {
    use super::*;

    #[test]
    fn returns_a_valid_svg_string_with_correct_dimensions() {
        let svg = default_options().svg();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
        assert!(svg.contains(r#"width="800""#));
        assert!(svg.contains(r#"height="600""#));
        assert!(svg.contains(r#"viewBox="0 0 800 600""#));
    }

    #[test]
    fn contains_a_rect_element_with_the_background_color() {
        let svg = default_options().svg();
        assert!(svg.contains("<rect"));
        assert!(svg.contains(r##"fill="#cccccc""##));
    }

    #[test]
    fn contains_a_text_element_with_the_text_color() {
        let svg = default_options().svg();
        assert!(svg.contains("<text"));
        assert!(svg.contains(r##"fill="#666666""##));
    }

    #[test]
    fn uses_default_text_w_x_h_when_text_is_empty() {
        assert!(default_options().svg().contains(">800x600</text>"));
    }

    #[test]
    fn uses_custom_text_when_provided() {
        let svg = with(|o| o.text = "Hello World".to_owned()).svg();
        assert!(svg.contains(">Hello World</text>"));
        assert!(!svg.contains("800x600"));
    }

    #[test]
    fn has_correct_text_positioning_attributes() {
        let svg = default_options().svg();
        assert!(svg.contains(r#"text-anchor="middle""#));
        assert!(svg.contains(r#"dominant-baseline="middle""#));
        assert!(svg.contains(r#"x="50%""#));
        assert!(svg.contains(r#"y="50%""#));
    }

    #[test]
    fn handles_very_small_dimensions_10x10() {
        let svg = with(|o| (o.height, o.width) = (10, 10)).svg();
        assert!(svg.contains(r#"width="10""#));
        assert!(svg.contains(r#"height="10""#));
        assert!(svg.contains("<text"));
        assert!(svg.contains(r#"font-size="10""#));
    }

    #[test]
    fn handles_very_large_dimensions_4000x4000() {
        let svg = with(|o| (o.height, o.width) = (4000, 4000)).svg();
        assert!(svg.contains(r#"width="4000""#));
        assert!(svg.contains(r#"height="4000""#));
        assert!(svg.contains(r#"viewBox="0 0 4000 4000""#));
    }

    #[test]
    fn handles_1x1_dimensions() {
        let svg = with(|o| (o.height, o.width) = (1, 1)).svg();
        assert!(svg.contains(r#"width="1""#));
        assert!(svg.contains(r#"height="1""#));
        assert!(svg.contains(r#"font-size="10""#));
    }

    #[test]
    fn escapes_special_xml_characters_in_text() {
        let svg = with(|o| o.text = r#"<script>&"test"</script>"#.to_owned()).svg();
        assert!(svg.contains("&lt;script&gt;&amp;&quot;test&quot;&lt;/script&gt;"));
        assert!(!svg.contains("<script>"));
    }

    #[test]
    fn escapes_special_xml_characters_in_colors() {
        let svg = with(|o| o.bg_color = r#""red""#.to_owned()).svg();
        assert!(svg.contains(r#"fill="&quot;red&quot;""#));
    }

    #[test]
    fn calculates_font_size_based_on_smaller_dimension() {
        let svg = with(|o| (o.height, o.width) = (200, 800)).svg();
        assert!(svg.contains(r#"font-size="25""#));
    }

    #[test]
    fn shrinks_font_size_for_long_text_to_prevent_overflow() {
        let svg = with(|o| {
            (o.height, o.width) = (200, 200);
            o.text = "ABCDEFGHIJKLMNOP".to_owned();
        })
        .svg();
        let size = font_size_of(&svg);
        assert!(size < 25.0);
        assert!(size >= 10.0);
    }
}

mod placeholder_presets {
    use super::*;

    fn find(label: &str) -> Preset {
        *PRESETS.iter().find(|p| p.label == label).unwrap()
    }

    #[test]
    fn contains_expected_preset_entries() {
        let labels: Vec<_> = PRESETS.iter().map(|p| p.label).collect();
        for expected in ["Thumbnail", "Avatar", "Banner", "Hero"] {
            assert!(labels.contains(&expected), "{expected}");
        }
    }

    #[test]
    fn has_thumbnail_preset_with_150x150_dimensions() {
        assert_eq!(
            find("Thumbnail"),
            Preset {
                height: 150,
                label: "Thumbnail",
                width: 150
            }
        );
    }

    #[test]
    fn has_banner_preset_with_1200x630_dimensions() {
        assert_eq!(
            find("Banner"),
            Preset {
                height: 630,
                label: "Banner",
                width: 1200
            }
        );
    }

    #[test]
    fn has_hero_preset_with_1920x1080_dimensions() {
        assert_eq!(
            find("Hero"),
            Preset {
                height: 1080,
                label: "Hero",
                width: 1920
            }
        );
    }

    #[test]
    fn has_card_preset_with_300x200_dimensions() {
        assert_eq!(
            find("Card"),
            Preset {
                height: 200,
                label: "Card",
                width: 300
            }
        );
    }

    #[test]
    fn has_all_presets_with_positive_dimensions() {
        for preset in PRESETS {
            assert!(preset.width > 0);
            assert!(preset.height > 0);
        }
    }
}
