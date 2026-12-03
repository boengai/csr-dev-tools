//! Every case of `main`'s `src/utils/color-picker.spec.ts` and
//! `color-picker.dom.spec.ts`, and the cases of `ImageColorPicker.dom.spec.tsx`
//! that are about the pixels. The differential test against `main`'s own
//! functions is `tests/javascript.rs`.

use super::*;

/// `rgbToHex` of the spec, which `pixel_to_color` holds in `hex`.
fn hex(r: u8, g: u8, b: u8) -> String {
    pixel_to_color(r, g, b).hex
}

fn hsl_of(r: u8, g: u8, b: u8) -> String {
    pixel_to_color(r, g, b).hsl
}

mod colour {
    use super::*;

    #[test]
    fn rgb_is_converted_to_hex() {
        assert_eq!(hex(255, 0, 0), "#ff0000");
        assert_eq!(hex(0, 128, 255), "#0080ff");
        assert_eq!(hex(0, 0, 0), "#000000");
        assert_eq!(hex(255, 255, 255), "#ffffff");
    }

    #[test]
    fn a_channel_below_16_is_padded_to_two_digits() {
        assert_eq!(hex(1, 2, 15), "#01020f");
    }

    #[test]
    fn rgb_is_converted_to_hsl() {
        assert_eq!(hsl_of(255, 0, 0), "hsl(0 100% 50%)");
        assert_eq!(hsl_of(0, 0, 0), "hsl(0 0% 0%)");
        assert_eq!(hsl_of(255, 255, 255), "hsl(0 0% 100%)");
    }

    #[test]
    fn a_pixel_is_all_three_formats() {
        let color = pixel_to_color(59, 130, 246);
        assert_eq!(color.hex, "#3b82f6");
        assert_eq!(color.rgb, "rgb(59, 130, 246)");
        assert_eq!(color.hsl, "hsl(217 91% 60%)");
    }

    #[test]
    fn hsl_is_written_with_whole_numbers_on_every_branch() {
        // The hue comes from red, green or blue being the largest, and a
        // negative red-to-green gap wraps round to the top of the circle.
        assert_eq!(hsl_of(0, 255, 0), "hsl(120 100% 50%)");
        assert_eq!(hsl_of(0, 0, 255), "hsl(240 100% 50%)");
        assert_eq!(hsl_of(255, 0, 128), "hsl(330 100% 50%)");
        assert_eq!(hsl_of(128, 128, 128), "hsl(0 0% 50%)");
        // Lightness above one half takes the other saturation formula.
        assert_eq!(hsl_of(200, 150, 150), "hsl(0 31% 69%)");
        assert_eq!(hsl_of(100, 50, 50), "hsl(0 33% 29%)");
        // A hue just under a full turn rounds up to one.
        assert_eq!(hsl_of(255, 0, 1), "hsl(360 100% 50%)");
    }
}

mod point {
    use super::*;

    /// The spec's canvas: 200 by 100 pixels, shown at 100 by 50 pixels.
    const IMAGE: (u32, u32) = (200, 100);
    const SHOWN: (f64, f64) = (100.0, 50.0);

    #[test]
    fn a_point_on_the_image_is_scaled_to_a_pixel_of_it() {
        // The viewport point (60, 45) of a rect at (10, 20).
        assert_eq!(
            pixel_under((60.0 - 10.0, 45.0 - 20.0), SHOWN, IMAGE),
            Some((100, 50))
        );
    }

    #[test]
    fn a_point_outside_the_image_is_clamped_to_its_edge() {
        assert_eq!(
            pixel_under((10_000.0, -10_000.0), SHOWN, IMAGE),
            Some((199, 0))
        );
        assert_eq!(pixel_under((-0.5, 50.0), SHOWN, IMAGE), Some((0, 99)));
        assert_eq!(
            pixel_under((f64::INFINITY, f64::NEG_INFINITY), SHOWN, IMAGE),
            Some((199, 0))
        );
    }

    #[test]
    fn the_pixel_is_the_one_the_point_is_inside() {
        // 40 by 20 pixels shown at 80 by 40: two shown pixels to each.
        assert_eq!(
            pixel_under((0.0, 0.0), (80.0, 40.0), (40, 20)),
            Some((0, 0))
        );
        assert_eq!(
            pixel_under((1.99, 1.99), (80.0, 40.0), (40, 20)),
            Some((0, 0))
        );
        assert_eq!(
            pixel_under((2.0, 2.0), (80.0, 40.0), (40, 20)),
            Some((1, 1))
        );
        assert_eq!(
            pixel_under((79.9, 39.9), (80.0, 40.0), (40, 20)),
            Some((39, 19))
        );
        // A point on the far edge is in the last pixel.
        assert_eq!(
            pixel_under((80.0, 40.0), (80.0, 40.0), (40, 20)),
            Some((39, 19))
        );
    }

    #[test]
    fn the_axes_are_scaled_apart() {
        assert_eq!(
            pixel_under((10.0, 10.0), (100.0, 10.0), (10, 100)),
            Some((1, 100 - 1))
        );
    }

    #[test]
    fn an_image_shown_smaller_or_larger_than_it_is_scaled_either_way() {
        assert_eq!(
            pixel_under((5.0, 5.0), (10.0, 10.0), (100, 100)),
            Some((50, 50))
        );
        assert_eq!(
            pixel_under((50.0, 50.0), (100.0, 100.0), (10, 10)),
            Some((5, 5))
        );
    }

    #[test]
    fn nothing_is_under_a_point_when_the_image_or_its_shown_size_has_no_area() {
        assert_eq!(pixel_under((1.0, 1.0), (0.0, 50.0), IMAGE), None);
        assert_eq!(pixel_under((1.0, 1.0), (100.0, 0.0), IMAGE), None);
        assert_eq!(pixel_under((1.0, 1.0), (f64::NAN, 50.0), IMAGE), None);
        assert_eq!(pixel_under((1.0, 1.0), (-5.0, 50.0), IMAGE), None);
        assert_eq!(pixel_under((1.0, 1.0), SHOWN, (0, 100)), None);
        assert_eq!(pixel_under((1.0, 1.0), SHOWN, (200, 0)), None);
    }
}

mod files {
    use super::*;

    #[test]
    fn only_an_image_is_read() {
        assert!(is_image("image/png"));
        assert!(is_image("image/svg+xml"));
        assert!(!is_image("text/plain"));
        assert!(!is_image(""));
        // The prefix is matched as `main` matches it, with its case.
        assert!(!is_image("IMAGE/PNG"));
        assert!(!is_image("image"));
    }

    #[test]
    fn a_file_over_64_mib_is_refused() {
        assert!(can_read(0));
        assert!(can_read(64 * 1024 * 1024));
        assert!(!can_read(64 * 1024 * 1024 + 1));
    }

    #[test]
    fn the_colour_of_a_read_leaves_the_alpha_out() {
        assert_eq!(color_of(&[59, 130, 246, 255]), pixel_to_color(59, 130, 246));
        assert_eq!(color_of(&[59, 130, 246, 0]), pixel_to_color(59, 130, 246));
    }

    #[test]
    fn a_short_read_is_black_where_it_gives_no_byte() {
        assert_eq!(color_of(&[]), pixel_to_color(0, 0, 0));
        assert_eq!(color_of(&[255]), pixel_to_color(255, 0, 0));
        assert_eq!(color_of(&[255, 128]), pixel_to_color(255, 128, 0));
    }

    #[test]
    fn an_image_has_pixels_when_neither_side_is_empty() {
        assert!(has_pixels(1, 1));
        assert!(!has_pixels(0, 100));
        assert!(!has_pixels(100, 0));
        assert!(!has_pixels(0, 0));
    }

    #[test]
    fn an_image_is_drawn_when_it_has_not_too_many_pixels() {
        assert!(can_draw(1, 1));
        assert!(can_draw(11_585, 11_585));
        assert!(can_draw(134_217_728, 1));
        assert!(!can_draw(134_217_729, 1));
        assert!(!can_draw(20_000, 20_000));
        // Neither side overflows when they are multiplied.
        assert!(!can_draw(u32::MAX, u32::MAX));
    }
}

mod canvas {
    use super::*;

    #[test]
    fn an_image_that_fits_is_drawn_at_its_own_size() {
        assert_eq!(canvas_size(1, 1), (1, 1));
        assert_eq!(canvas_size(4096, 4096), (4096, 4096));
        assert_eq!(canvas_size(16_384, 1024), (16_384, 1024));
    }

    #[test]
    fn a_larger_image_is_scaled_down_to_the_same_shape_within_the_limit() {
        // A 6000 by 4000 photo, 24 million pixels.
        let (width, height) = canvas_size(6000, 4000);
        assert!(u64::from(width) * u64::from(height) <= MAX_CANVAS_PIXELS);
        assert_eq!((width, height), (5016, 3344));
        // Each side is the largest that keeps to the limit, so the shape holds.
        assert_eq!(canvas_size(4097, 4096), (4096, 4095));
    }

    #[test]
    fn a_long_image_is_scaled_to_the_longest_side() {
        assert_eq!(canvas_size(16_384, 1000), (16_384, 1000));
        assert_eq!(canvas_size(16_385, 1000), (16_384, 999));
        // Too many pixels as well as too long: the smaller scale holds.
        assert_eq!(canvas_size(32_768, 10_000), (7414, 2262));
    }

    #[test]
    fn a_side_never_scales_to_nothing() {
        assert_eq!(canvas_size(134_217_728, 1), (16_384, 1));
        assert_eq!(canvas_size(1, 134_217_728), (1, 16_384));
    }
}

mod palette {
    use super::*;

    fn color(shade: u8) -> PickedColor {
        pixel_to_color(shade, shade, shade)
    }

    fn hexes(palette: &Palette) -> Vec<&str> {
        palette
            .swatches()
            .iter()
            .map(|s| s.color.hex.as_str())
            .collect()
    }

    #[test]
    fn a_new_palette_is_empty() {
        let palette = Palette::default();
        assert!(palette.is_empty());
        assert_eq!(palette.len(), 0);
    }

    #[test]
    fn the_newest_pick_is_first() {
        let mut palette = Palette::default();
        palette.pick(color(1));
        palette.pick(color(2));
        assert_eq!(hexes(&palette), ["#020202", "#010101"]);
        assert_eq!(palette.len(), 2);
        assert!(!palette.is_empty());
    }

    #[test]
    fn a_palette_keeps_ten_and_drops_the_oldest() {
        let mut palette = Palette::default();
        for shade in 0..12 {
            palette.pick(color(shade));
        }
        assert_eq!(palette.len(), PALETTE_LIMIT);
        assert_eq!(palette.swatches()[0].color.hex, "#0b0b0b");
        assert_eq!(palette.swatches()[9].color.hex, "#020202");
    }

    #[test]
    fn the_same_colour_picked_twice_is_two_swatches_with_two_ids() {
        let mut palette = Palette::default();
        palette.pick(color(7));
        palette.pick(color(7));
        let ids: Vec<u32> = palette.swatches().iter().map(|s| s.id).collect();
        assert_eq!(ids, [1, 0]);
    }

    #[test]
    fn clearing_empties_it_and_the_ids_go_on() {
        let mut palette = Palette::default();
        palette.pick(color(1));
        palette.clear();
        assert!(palette.is_empty());
        palette.pick(color(2));
        assert_eq!(palette.swatches()[0].id, 1);
    }
}
