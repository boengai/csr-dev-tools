//! The cases of `src/utils/resample.spec.ts` that are not Pillow fixtures
//! (`pillow.rs` holds those), and the refusals and options of `resample.ts`.

#[cfg(test)]
mod spec {
    use logic_resample::{
        Rect, ReduceCache, ResampleError, ResampleOptions, RgbaPixels, prepare, resample_prepared,
        resample_rgba,
    };

    fn byte(n: u32) -> u8 {
        u8::try_from(n % 256).unwrap()
    }

    fn fill(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> RgbaPixels {
        let mut data = Vec::new();
        for y in 0..height {
            for x in 0..width {
                data.extend(pixel(x, y));
            }
        }
        RgbaPixels::new(width, height, data).unwrap()
    }

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    fn full_box(pixels: &RgbaPixels) -> Rect {
        rect(
            0.0,
            0.0,
            f64::from(pixels.width()),
            f64::from(pixels.height()),
        )
    }

    fn pixels_of(pixels: &RgbaPixels) -> Vec<[u8; 4]> {
        pixels.rgba().as_chunks::<4>().0.to_vec()
    }

    fn resample(source: &RgbaPixels, region: Rect, width: u32, height: u32) -> RgbaPixels {
        resample_rgba(source, region, width, height, ResampleOptions::default()).unwrap()
    }

    #[test]
    fn un_premultiplies_opaque_sources_too_as_pillow_does_when_reduce_lowers_alpha() {
        // Pillow's reduce() multiplier is truncated, so averaging a huge all-255
        // block gives alpha 254; Pillow then un-premultiplies RGB back to 255:
        // Image.new('RGBA', (2048, 2048), 'white').resize((3, 2), LANCZOS, reducing_gap=3)
        let white = fill(2048, 2048, |_, _| [255, 255, 255, 255]);
        let options = ResampleOptions {
            reducing_gap: Some(3.0),
            reduce_cache: None,
        };

        let output = resample_rgba(&white, full_box(&white), 3, 2, options).unwrap();

        assert_eq!(pixels_of(&output), [[255, 255, 255, 254]; 6]);
    }

    #[test]
    fn averages_a_1px_checkerboard_to_mid_grey_at_a_6_67x_reduction_instead_of_aliasing() {
        let checker = fill(100, 100, |x, y| {
            if (x + y) % 2 == 0 {
                [255, 255, 255, 255]
            } else {
                [0, 0, 0, 255]
            }
        });

        let output = resample(&checker, full_box(&checker), 15, 15);

        // Pillow gives 127-128 everywhere; a fixed 2x2-tap filter gives values near 0 and 255.
        let channels: Vec<u8> = pixels_of(&output)
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        assert!(channels.iter().min().unwrap() >= &126);
        assert!(channels.iter().max().unwrap() <= &129);
    }

    #[test]
    fn keeps_a_solid_colour_exactly() {
        let solid = fill(37, 23, |_, _| [200, 100, 50, 255]);

        let output = resample(&solid, full_box(&solid), 5, 4);

        assert_eq!(pixels_of(&output), [[200, 100, 50, 255]; 20]);
    }

    #[test]
    fn does_not_darken_opaque_pixels_that_border_fully_transparent_black() {
        let half = fill(40, 20, |x, _| {
            if x < 20 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 0, 0]
            }
        });

        let output = resample(&half, full_box(&half), 7, 4);

        let edge_and_opaque: Vec<_> = pixels_of(&output)
            .into_iter()
            .filter(|p| p[3] >= 64)
            .collect();
        assert!(edge_and_opaque.iter().any(|p| p[3] < 250));
        for p in edge_and_opaque {
            assert_eq!(&p[..3], &[255, 0, 0]);
        }
    }

    #[test]
    fn resamples_the_requested_source_box_not_the_whole_image() {
        // Blue only within 10px of the left/right edges. The box x=40..60 at 5x has a
        // ±15px kernel, so it reaches x=27.5..72.5: all red. Ignoring the box offset
        // (x=0..20) or its size (whole 100px row) pulls in blue.
        let blue_edges = fill(100, 20, |x, _| {
            if (10..90).contains(&x) {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            }
        });

        let output = resample(&blue_edges, rect(40.0, 0.0, 20.0, 20.0), 4, 4);

        assert_eq!(pixels_of(&output), [[255, 0, 0, 255]; 16]);
    }

    #[test]
    fn prepare_premultiplies_the_given_buffer_so_a_reader_holds_one_full_size_copy() {
        let source = fill(2, 1, |x, _| {
            if x == 0 {
                [200, 100, 50, 128]
            } else {
                [10, 20, 30, 255]
            }
        });

        let prepared = prepare(source);

        // Pillow's RGBA → RGBa: round(c * a / 255).
        assert_eq!(prepared.rgba(), [100, 50, 25, 128, 10, 20, 30, 255]);
        assert!(!prepared.is_opaque());
        assert_eq!((prepared.width(), prepared.height()), (2, 1));
    }

    #[test]
    fn prepare_of_a_clone_leaves_the_source_untouched() {
        let source = fill(1, 1, |_, _| [200, 100, 50, 128]);

        let prepared = prepare(source.clone());

        assert_eq!(source.rgba(), [200, 100, 50, 128]);
        assert_eq!(prepared.rgba(), [100, 50, 25, 128]);
    }

    #[test]
    fn prepare_leaves_an_opaque_image_as_it_is() {
        let source = fill(2, 1, |x, _| [byte(x), 9, 200, 255]);

        let prepared = prepare(source.clone());

        assert!(prepared.is_opaque());
        assert_eq!(prepared.rgba(), source.rgba());
    }

    #[test]
    fn prepare_premultiplies_with_pillow_rounding() {
        // c * a / 255, rounded: 255 * 1 / 255 = 1, 200 * 128 / 255 = 100.39, 1 * 127 / 255 = 0.49,
        // 128 * 255 would not change; 3 * 254 / 255 = 2.99 → 3.
        let source = fill(4, 1, |x, _| match x {
            0 => [255, 255, 255, 1],
            1 => [200, 200, 200, 128],
            2 => [1, 1, 1, 127],
            _ => [3, 3, 3, 254],
        });

        let prepared = prepare(source);

        assert_eq!(
            prepared.rgba(),
            [1, 1, 1, 1, 100, 100, 100, 128, 0, 0, 0, 127, 3, 3, 3, 254]
        );
    }

    #[test]
    fn copies_the_source_only_when_the_box_and_the_size_are_the_whole_image() {
        let source = fill(9, 7, |x, y| [byte(x * 20), byte(y * 30), 5, 200]);
        let at = |x: f64, y: f64, width: f64, height: f64| rect(x, y, width, height);
        let cases = [
            ("a smaller height", at(0.0, 0.0, 9.0, 7.0), 9, 3),
            ("a smaller width", at(0.0, 0.0, 9.0, 7.0), 4, 7),
            ("a box from x", at(1.0, 0.0, 8.0, 7.0), 9, 7),
            ("a box from y", at(0.0, 1.0, 9.0, 6.0), 9, 7),
            ("a narrower box", at(0.0, 0.0, 8.0, 7.0), 9, 7),
            ("a shorter box", at(0.0, 0.0, 9.0, 6.0), 9, 7),
        ];

        for (name, region, width, height) in cases {
            let output = resample(&source, region, width, height);

            assert_ne!(output.rgba(), source.rgba(), "{name}");
        }
        assert_eq!(resample(&source, full_box(&source), 9, 7), source);
    }

    #[test]
    fn rgba_pixels_hold_exactly_four_bytes_per_pixel() {
        let pixels = RgbaPixels::new(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        assert_eq!((pixels.width(), pixels.height()), (2, 1));
        assert_eq!(pixels.rgba(), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(pixels.into_rgba(), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(RgbaPixels::new(2, 1, vec![0; 7]), None);
        assert_eq!(RgbaPixels::new(2, 1, vec![0; 9]), None);
        assert_eq!(RgbaPixels::new(u32::MAX, u32::MAX, Vec::new()), None);
    }

    #[test]
    fn refuses_a_size_of_zero() {
        let source = fill(4, 4, |_, _| [1, 2, 3, 255]);
        let whole = full_box(&source);

        for (width, height) in [(0, 2), (2, 0), (0, 0)] {
            let result = resample_rgba(&source, whole, width, height, ResampleOptions::default());
            assert_eq!(result, Err(ResampleError::InvalidSize));
        }
    }

    #[test]
    fn refuses_a_reducing_gap_below_one_or_not_a_number() {
        let source = fill(8, 8, |_, _| [1, 2, 3, 255]);
        let whole = full_box(&source);

        for gap in [0.0, 0.99, -3.0, f64::NAN] {
            let options = ResampleOptions {
                reducing_gap: Some(gap),
                reduce_cache: None,
            };
            let result = resample_rgba(&source, whole, 2, 2, options);
            assert_eq!(result, Err(ResampleError::InvalidReducingGap), "{gap}");
        }
        for gap in [1.0, 2.5, f64::INFINITY] {
            let options = ResampleOptions {
                reducing_gap: Some(gap),
                reduce_cache: None,
            };
            assert!(
                resample_rgba(&source, whole, 2, 2, options).is_ok(),
                "{gap}"
            );
        }
    }

    #[test]
    fn refuses_a_box_without_size_or_outside_the_source() {
        let source = fill(30, 20, |_, _| [1, 2, 3, 255]);
        let boxes = [
            rect(0.0, 0.0, 0.0, 20.0),
            rect(0.0, 0.0, 30.0, 0.0),
            rect(-1.0, 0.0, 10.0, 10.0),
            rect(0.0, -1.0, 10.0, 10.0),
            rect(0.0, 0.0, 31.0, 20.0),
            rect(0.0, 0.0, 30.0, 21.0),
            rect(20.0, 0.0, 11.0, 10.0),
            rect(0.0, 15.0, 10.0, 6.0),
            rect(f64::NAN, 0.0, 10.0, 10.0),
            rect(0.0, 0.0, f64::INFINITY, 10.0),
        ];

        for region in boxes {
            let result = resample_rgba(&source, region, 5, 5, ResampleOptions::default());
            assert_eq!(result, Err(ResampleError::InvalidBox), "{region:?}");
        }
    }

    #[test]
    fn takes_a_box_a_float_past_the_edge() {
        let source = fill(30, 20, |x, y| [byte(x), byte(y), 7, 255]);

        let inside = resample(&source, rect(0.0, 0.0, 30.0, 20.0), 6, 4);
        let past = resample(&source, rect(0.0, 0.0, 30.0 + 5e-7, 20.0 + 5e-7), 6, 4);

        assert_eq!(past, inside);
        let over = resample_rgba(
            &source,
            rect(0.0, 0.0, 30.0 + 5e-6, 20.0),
            6,
            4,
            ResampleOptions::default(),
        );
        assert_eq!(over, Err(ResampleError::InvalidBox));
    }

    #[test]
    fn resample_prepared_does_not_change_the_source_and_fills_a_shared_cache() {
        let source = prepare(fill(120, 90, |x, y| [byte(x), byte(y), 3, 255]));
        let before = source.clone();
        let mut cache = ReduceCache::new();
        assert!(cache.is_empty());
        let whole = rect(0.0, 0.0, 120.0, 90.0);

        for _ in 0..2 {
            let options = ResampleOptions {
                reducing_gap: Some(2.0),
                reduce_cache: Some(&mut cache),
            };
            resample_prepared(&source, whole, 20, 15, options).unwrap();
        }

        assert_eq!(source, before);
        assert_eq!(cache.len(), 1);
        assert!(!cache.is_empty());
    }

    #[test]
    fn refuses_a_result_too_large_to_exist() {
        let source = fill(4, 4, |_, _| [1, 2, 3, 255]);

        let result = resample_rgba(
            &source,
            full_box(&source),
            u32::MAX,
            u32::MAX,
            ResampleOptions::default(),
        );

        assert_eq!(result, Err(ResampleError::TooLarge));
    }

    #[test]
    fn allocates_only_the_buffers_the_chosen_pass_order_needs() {
        // 1 x 40,000 to 40,000 x 1 runs the vertical pass first, so no 40,000 x 40,000 buffer.
        let tall = fill(1, 40_000, |_, y| [byte(y), 7, 7, 255]);
        let wide = fill(40_000, 1, |x, _| [byte(x), 7, 7, 255]);

        let squeezed = resample(&tall, full_box(&tall), 40_000, 1);
        let back = resample(&wide, full_box(&wide), 1, 40_000);

        assert_eq!((squeezed.width(), squeezed.height()), (40_000, 1));
        assert_eq!((back.width(), back.height()), (1, 40_000));
    }

    #[test]
    fn refuses_a_bad_box_or_gap_before_copying_a_translucent_source() {
        let source = fill(30, 20, |x, _| [1, 2, 3, byte(x * 8)]);
        let outside = rect(0.0, 0.0, 31.0, 20.0);

        let bad_box = resample_rgba(&source, outside, 5, 5, ResampleOptions::default());
        let options = ResampleOptions {
            reducing_gap: Some(0.5),
            reduce_cache: None,
        };
        let bad_gap = resample_rgba(&source, full_box(&source), 5, 5, options);

        assert_eq!(bad_box, Err(ResampleError::InvalidBox));
        assert_eq!(bad_gap, Err(ResampleError::InvalidReducingGap));
    }

    #[test]
    fn refuses_a_source_with_no_pixels_whatever_the_box() {
        let flat = RgbaPixels::new(0, 8, Vec::new()).unwrap();
        let thin = RgbaPixels::new(8, 0, Vec::new()).unwrap();
        let sliver = rect(0.0, 0.0, 1e-7, 1e-7);

        for source in [flat, thin] {
            let result = resample_rgba(&source, sliver, 1, 1, ResampleOptions::default());
            assert_eq!(result, Err(ResampleError::InvalidBox));
        }
    }

    #[test]
    fn refuses_an_empty_identity_resize() {
        let empty = RgbaPixels::new(0, 5, Vec::new()).unwrap();
        let whole = rect(0.0, 0.0, 0.0, 5.0);

        let result = resample_rgba(&empty, whole, 0, 5, ResampleOptions::default());

        assert_eq!(result, Err(ResampleError::InvalidSize));
    }

    #[test]
    fn resamples_an_opaque_source_as_its_prepared_self() {
        let source = fill(30, 20, |x, y| [byte(x * 8), byte(y * 12), 9, 255]);
        let whole = full_box(&source);

        let direct = resample(&source, whole, 7, 5);
        let prepared = resample_prepared(
            &prepare(source.clone()),
            whole,
            7,
            5,
            ResampleOptions::default(),
        )
        .unwrap();

        assert_eq!(direct, prepared);
    }

    #[test]
    fn error_messages_are_reacts() {
        assert_eq!(
            ResampleError::InvalidSize.to_string(),
            "Invalid resample size: width and height must be positive integers"
        );
        assert_eq!(
            ResampleError::InvalidReducingGap.to_string(),
            "Invalid reducing gap: it must be 1 or greater"
        );
        assert_eq!(
            ResampleError::InvalidBox.to_string(),
            "Invalid resample box: it must have a positive size and lie within the source"
        );
    }
}
