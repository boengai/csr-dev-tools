//! What `main`'s `ImageColorPicker.tsx` draws that the state decides.

use dioxus::core::{AttributeValue, Mutation};
use logic_color_picker::pixel_to_color;

use super::*;

mod page;

use page::{Args, Page, render};

fn palette_of(shades: &[u8]) -> Palette {
    let mut palette = Palette::default();
    for shade in shades {
        palette.pick(pixel_to_color(*shade, *shade, *shade));
    }
    palette
}

mod empty {
    use super::*;

    fn page() -> Page {
        render(Args::default())
    }

    #[test]
    fn the_empty_tool_asks_for_an_image_and_a_click() {
        let page = page();
        assert!(page.says("Select Image"));
        assert!(page.says("Palette (0/10)"));
        assert!(page.says(PROMPT));
        assert!(!page.says("Clear Palette"));
    }

    #[test]
    fn the_picker_takes_one_image() {
        let page = page();
        assert_eq!(page.attrs("accept"), ["image/*"]);
        assert_eq!(page.attrs("name"), ["image-color-picker"]);
    }

    #[test]
    fn no_image_is_shown_and_no_colour_is_under_the_pointer() {
        let page = page();
        assert_eq!(page.attrs("src").len(), 0);
        assert_eq!(page.attrs("background-color").len(), 0);
    }
}

mod image {
    use super::*;

    #[test]
    fn an_image_is_shown_by_its_url_and_named() {
        let page = render(Args {
            url: Some("blob:image".to_owned()),
            ..Args::default()
        });
        assert_eq!(page.attrs("src"), ["blob:image"]);
        assert_eq!(page.attrs("alt"), [picture::ALT]);
    }

    #[test]
    fn the_colour_under_the_pointer_is_a_swatch_and_its_hex() {
        let page = render(Args {
            hover: Some(pixel_to_color(59, 130, 246)),
            ..Args::default()
        });
        assert!(page.says("#3b82f6"));
        assert_eq!(page.attrs("background-color"), ["#3b82f6"]);
    }
}

mod palette {
    use super::*;

    fn picked() -> Page {
        render(Args {
            palette: palette_of(&[1, 2]),
            ..Args::default()
        })
    }

    #[test]
    fn the_palette_counts_its_colours_and_offers_to_clear_them() {
        let page = picked();
        assert!(page.says("Palette (2/10)"));
        assert!(page.says("Clear Palette"));
        assert!(!page.says(PROMPT));
    }

    #[test]
    fn each_colour_is_its_swatch_and_three_formats_newest_first() {
        let page = picked();
        assert_eq!(page.attrs("background-color"), ["#020202", "#010101"]);
        for format in [
            "#020202",
            "rgb(2, 2, 2)",
            "hsl(0 0% 1%)",
            "#010101",
            "rgb(1, 1, 1)",
            "hsl(0 0% 0%)",
        ] {
            assert!(page.says(format), "{format}");
        }
    }

    #[test]
    fn each_format_has_its_own_copy_button() {
        let page = picked();
        let labels = page.attrs("aria-label");
        for format in ["HEX", "RGB", "HSL"] {
            let name = format!("Copy {format} to clipboard");
            assert_eq!(
                labels.iter().filter(|label| **label == name).count(),
                2,
                "{name}"
            );
        }
    }

    #[test]
    fn the_hex_is_lighter_than_the_other_formats() {
        let page = picked();
        let classes = page.attrs("class");
        let tone = |tone: &str| {
            classes
                .iter()
                .filter(|class| {
                    class.starts_with("font-mono text-body-xs") && class.ends_with(tone)
                })
                .count()
        };
        assert_eq!(tone("text-gray-200"), 2);
        assert_eq!(tone("text-gray-400"), 4);
    }

    #[test]
    fn a_full_palette_says_ten_of_ten() {
        let page = render(Args {
            palette: palette_of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            ..Args::default()
        });
        assert!(page.says("Palette (10/10)"));
        assert_eq!(page.attrs("background-color").len(), 10);
    }

    #[test]
    fn the_same_colour_twice_is_two_entries() {
        let page = render(Args {
            palette: palette_of(&[7, 7]),
            ..Args::default()
        });
        assert_eq!(page.attrs("background-color"), ["#070707", "#070707"]);
    }
}
